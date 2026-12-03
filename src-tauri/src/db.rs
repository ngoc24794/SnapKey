use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::crypto::{decrypt_secret, encrypt_secret};
use crate::models::{CreateSecretInput, SecretDetail, SecretSummary, SecretType, UpdateSecretInput};

pub struct VaultMeta {
    pub salt: String,
    pub verify_token: String,
    pub verify_nonce: String,
}

pub struct VaultDb {
    conn: Connection,
}

impl VaultDb {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create db directory: {e}"))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("failed to open sqlite db: {e}"))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS vault_meta (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                salt TEXT NOT NULL,
                verify_token TEXT NOT NULL,
                verify_nonce TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS secrets (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                tags TEXT NOT NULL,
                secret_type TEXT NOT NULL,
                encrypted_payload TEXT NOT NULL,
                nonce TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );",
        )
        .map_err(|e| format!("failed to initialize schema: {e}"))?;
        Ok(Self { conn })
    }

    pub fn is_initialized(&self) -> Result<bool, String> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM vault_meta WHERE id = 1", [], |row| {
                row.get(0)
            })
            .map_err(|e| format!("failed to query vault_meta: {e}"))?;
        Ok(count > 0)
    }

    pub fn get_meta(&self) -> Result<Option<VaultMeta>, String> {
        self.conn
            .query_row(
                "SELECT salt, verify_token, verify_nonce FROM vault_meta WHERE id = 1",
                [],
                |row| {
                    Ok(VaultMeta {
                        salt: row.get(0)?,
                        verify_token: row.get(1)?,
                        verify_nonce: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(|e| format!("failed to read vault_meta: {e}"))
    }

    pub fn init_meta(
        &self,
        salt: &str,
        verify_token: &str,
        verify_nonce: &str,
    ) -> Result<(), String> {
        if self.is_initialized()? {
            return Err("vault is already initialized".to_string());
        }
        let now = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO vault_meta (id, salt, verify_token, verify_nonce, updated_at)
                 VALUES (1, ?1, ?2, ?3, ?4)",
                params![salt, verify_token, verify_nonce, now],
            )
            .map_err(|e| format!("failed to insert vault_meta: {e}"))?;
        Ok(())
    }

    pub fn list_secrets(&self) -> Result<Vec<SecretSummary>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, title, tags, secret_type, updated_at
                 FROM secrets
                 ORDER BY updated_at DESC",
            )
            .map_err(|e| format!("failed to prepare list_secrets: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let title: String = row.get(1)?;
                let tags_raw: String = row.get(2)?;
                let secret_type_raw: String = row.get(3)?;
                let updated_at: String = row.get(4)?;
                Ok((id, title, tags_raw, secret_type_raw, updated_at))
            })
            .map_err(|e| format!("failed to query secrets: {e}"))?;

        let mut results = Vec::new();
        for row in rows {
            let (id, title, tags_raw, secret_type_raw, updated_at) =
                row.map_err(|e| format!("failed to read secret row: {e}"))?;
            let tags: Vec<String> = serde_json::from_str(&tags_raw)
                .map_err(|e| format!("invalid tags json: {e}"))?;
            let secret_type = SecretType::from_db(&secret_type_raw)?;
            results.push(SecretSummary {
                id,
                title,
                tags,
                secret_type,
                updated_at,
            });
        }
        Ok(results)
    }

    pub fn get_secret(&self, id: &str, key: &[u8; 32]) -> Result<SecretDetail, String> {
        let row = self
            .conn
            .query_row(
                "SELECT id, title, tags, secret_type, encrypted_payload, nonce, updated_at
                 FROM secrets
                 WHERE id = ?1",
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| format!("failed to query secret: {e}"))?
            .ok_or_else(|| format!("secret not found: {id}"))?;

        let (id, title, tags_raw, secret_type_raw, encrypted_payload, nonce, updated_at) = row;
        let tags: Vec<String> =
            serde_json::from_str(&tags_raw).map_err(|e| format!("invalid tags json: {e}"))?;
        let secret_type = SecretType::from_db(&secret_type_raw)?;
        let decrypted = decrypt_secret(key, &encrypted_payload, &nonce)?;

        Ok(SecretDetail {
            id,
            title,
            tags,
            secret_type,
            updated_at,
            secret: decrypted.to_string(),
        })
    }

    pub fn create_secret(
        &self,
        input: &CreateSecretInput,
        key: &[u8; 32],
    ) -> Result<SecretSummary, String> {
        let id = cuid2::create_id();
        let tags_json = serde_json::to_string(&input.tags)
            .map_err(|e| format!("failed to serialize tags: {e}"))?;
        let (encrypted_payload, nonce) = encrypt_secret(key, &input.secret)?;
        let updated_at = Utc::now().to_rfc3339();

        self.conn
            .execute(
                "INSERT INTO secrets (id, title, tags, secret_type, encrypted_payload, nonce, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id,
                    input.title,
                    tags_json,
                    input.secret_type.as_str(),
                    encrypted_payload,
                    nonce,
                    updated_at
                ],
            )
            .map_err(|e| format!("failed to insert secret: {e}"))?;

        Ok(SecretSummary {
            id,
            title: input.title.clone(),
            tags: input.tags.clone(),
            secret_type: input.secret_type.clone(),
            updated_at,
        })
    }

    pub fn update_secret(
        &self,
        input: &UpdateSecretInput,
        key: &[u8; 32],
    ) -> Result<SecretSummary, String> {
        let tags_json = serde_json::to_string(&input.tags)
            .map_err(|e| format!("failed to serialize tags: {e}"))?;
        let (encrypted_payload, nonce) = encrypt_secret(key, &input.secret)?;
        let updated_at = Utc::now().to_rfc3339();

        let affected = self
            .conn
            .execute(
                "UPDATE secrets
                 SET title = ?1, tags = ?2, secret_type = ?3, encrypted_payload = ?4, nonce = ?5, updated_at = ?6
                 WHERE id = ?7",
                params![
                    input.title,
                    tags_json,
                    input.secret_type.as_str(),
                    encrypted_payload,
                    nonce,
                    updated_at,
                    input.id
                ],
            )
            .map_err(|e| format!("failed to update secret: {e}"))?;

        if affected == 0 {
            return Err(format!("secret not found: {}", input.id));
        }

        Ok(SecretSummary {
            id: input.id.clone(),
            title: input.title.clone(),
            tags: input.tags.clone(),
            secret_type: input.secret_type.clone(),
            updated_at,
        })
    }

    pub fn delete_secret(&self, id: &str) -> Result<(), String> {
        let affected = self
            .conn
            .execute("DELETE FROM secrets WHERE id = ?1", params![id])
            .map_err(|e| format!("failed to delete secret: {e}"))?;
        if affected == 0 {
            return Err(format!("secret not found: {id}"));
        }
        Ok(())
    }
}

pub fn resolve_vault_db_path(fallback_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return Ok(PathBuf::from(appdata).join("SnapKey").join("vault.db"));
        }
    }
    fallback_dir
        .map(|dir| dir.join("vault.db"))
        .ok_or_else(|| "unable to resolve vault.db path".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{create_verification_token, derive_key_from_b64_salt, generate_salt_b64, verify_key};

    fn temp_db_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("snapkey_test_{name}_{}.db", cuid2::create_id()))
    }

    #[test]
    fn vault_init_unlock_and_crud_lifecycle() {
        let path = temp_db_path("crud");
        let db = VaultDb::open(&path).unwrap();
        assert!(!db.is_initialized().unwrap());

        let salt = generate_salt_b64();
        let key = derive_key_from_b64_salt("MasterPass!2026", &salt).unwrap();
        let (verify_token, verify_nonce) = create_verification_token(&key).unwrap();
        db.init_meta(&salt, &verify_token, &verify_nonce).unwrap();
        assert!(db.is_initialized().unwrap());

        let meta = db.get_meta().unwrap().unwrap();
        let unlocked_key = derive_key_from_b64_salt("MasterPass!2026", &meta.salt).unwrap();
        assert!(verify_key(&unlocked_key, &meta.verify_token, &meta.verify_nonce));
        let bad_key = derive_key_from_b64_salt("WrongPass", &meta.salt).unwrap();
        assert!(!verify_key(&bad_key, &meta.verify_token, &meta.verify_nonce));

        let created = db
            .create_secret(
                &CreateSecretInput {
                    title: "Prod PostgreSQL".to_string(),
                    tags: vec!["prod".to_string(), "db".to_string()],
                    secret_type: SecretType::ConnectionString,
                    secret: "postgres://admin:topsecret@10.0.0.5:5432/prod".to_string(),
                },
                &unlocked_key,
            )
            .unwrap();
        assert!(cuid2::is_cuid2(&created.id));

        let list = db.list_secrets().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, created.id);
        assert_eq!(list[0].title, "Prod PostgreSQL");

        let detail = db.get_secret(&created.id, &unlocked_key).unwrap();
        assert_eq!(detail.secret, "postgres://admin:topsecret@10.0.0.5:5432/prod");

        let updated = db
            .update_secret(
                &UpdateSecretInput {
                    id: created.id.clone(),
                    title: "Prod PostgreSQL Updated".to_string(),
                    tags: vec!["prod".to_string(), "postgres".to_string()],
                    secret_type: SecretType::ConnectionString,
                    secret: "postgres://admin:newsecret@10.0.0.5:5432/prod".to_string(),
                },
                &unlocked_key,
            )
            .unwrap();
        assert_eq!(updated.title, "Prod PostgreSQL Updated");

        let detail_after = db.get_secret(&created.id, &unlocked_key).unwrap();
        assert_eq!(
            detail_after.secret,
            "postgres://admin:newsecret@10.0.0.5:5432/prod"
        );

        db.delete_secret(&created.id).unwrap();
        assert!(db.list_secrets().unwrap().is_empty());

        drop(db);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn zero_plaintext_leakage_in_vault_db_file() {
        let path = temp_db_path("leak");
        let sentinel = "SUPER_SECRET_TOKEN_987654321";

        {
            let db = VaultDb::open(&path).unwrap();
            let salt = generate_salt_b64();
            let key = derive_key_from_b64_salt("VaultPassword!99", &salt).unwrap();
            let (verify_token, verify_nonce) = create_verification_token(&key).unwrap();
            db.init_meta(&salt, &verify_token, &verify_nonce).unwrap();
            db.create_secret(
                &CreateSecretInput {
                    title: "Leak Check Entry".to_string(),
                    tags: vec!["test".to_string()],
                    secret_type: SecretType::Password,
                    secret: sentinel.to_string(),
                },
                &key,
            )
            .unwrap();
        }

        let raw_bytes = std::fs::read(&path).unwrap();
        let needle = sentinel.as_bytes();
        let leaked = raw_bytes
            .windows(needle.len())
            .any(|window| window == needle);
        assert!(!leaked);

        let _ = std::fs::remove_file(&path);
    }
}
