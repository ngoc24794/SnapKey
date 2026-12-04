use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use zeroize::Zeroizing;

use crate::crypto::{
    create_verification_token, decrypt_secret, derive_key_from_b64_salt, encrypt_secret,
    generate_salt_b64, verify_key,
};
use crate::models::{CreateSecretInput, SecretDetail, SecretSummary, SecretType, UpdateSecretInput};

pub struct VaultMeta {
    pub salt: String,
    pub verify_token: String,
    pub verify_nonce: String,
}

pub struct VaultDb {
    conn: Connection,
}

pub fn detect_secret_type(content: &str) -> SecretType {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return SecretType::Password;
    }

    let lower = trimmed.to_ascii_lowercase();
    let conn_prefixes = [
        "postgres://",
        "postgresql://",
        "mysql://",
        "mariadb://",
        "redis://",
        "rediss://",
        "mongodb://",
        "mongodb+srv://",
        "amqp://",
        "amqps://",
        "mssql://",
        "sqlserver://",
        "jdbc:",
    ];
    if conn_prefixes.iter().any(|p| lower.starts_with(p)) {
        return SecretType::ConnectionString;
    }
    if lower.contains("server=")
        && (lower.contains("database=")
            || lower.contains("initial catalog=")
            || lower.contains("uid=")
            || lower.contains("user id="))
    {
        return SecretType::ConnectionString;
    }

    let lines: Vec<&str> = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if !lines.is_empty() {
        let env_count = lines.iter().filter(|l| is_env_line(l)).count();
        if env_count == lines.len() || (lines.len() >= 2 && env_count * 2 >= lines.len()) {
            return SecretType::Env;
        }
    }

    if trimmed.contains('\n') || trimmed.contains(' ') {
        return SecretType::Note;
    }

    SecretType::Password
}

fn is_valid_field_key(key: &str) -> bool {
    let trimmed = key.trim();
    let char_count = trimmed.chars().count();
    if char_count == 0 || char_count > 40 {
        return false;
    }
    if trimmed.split_whitespace().count() > 3 {
        return false;
    }
    let forbidden = ['/', '\\', ';', '@', '?', '&', '{', '}', '[', ']', '"', '\'', '`', '$', '(', ')'];
    if trimmed.chars().any(|c| forbidden.contains(&c)) {
        return false;
    }
    trimmed
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ' '))
}

fn parse_field_line(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    let colon_pos = trimmed
        .find(": ")
        .or_else(|| trimmed.find(":\t"));
    let eq_pos = trimmed.find('=').filter(|&idx| {
        let before = &trimmed[..idx];
        !before.contains(' ')
            && !before.contains('\t')
            && !before.contains("://")
            && !before.contains(';')
    });

    let (sep_idx, sep_len) = match (colon_pos, eq_pos) {
        (Some(c), Some(e)) => {
            if c < e {
                (c, 2)
            } else {
                (e, 1)
            }
        }
        (Some(c), None) => (c, 2),
        (None, Some(e)) => (e, 1),
        (None, None) => return None,
    };

    let key = trimmed[..sep_idx].trim();
    let val = trimmed[sep_idx + sep_len..].trim();
    if !is_valid_field_key(key) || val.is_empty() {
        return None;
    }
    Some((key, val))
}

pub fn count_structured_fields(content: &str) -> usize {
    let data_lines: Vec<&str> = content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if data_lines.len() < 2 {
        return 0;
    }
    if data_lines.iter().all(|line| parse_field_line(line).is_some()) {
        data_lines.len()
    } else {
        0
    }
}

fn is_env_line(line: &str) -> bool {
    let Some((key, val)) = line.split_once('=') else {
        return false;
    };
    if key.is_empty() || val.is_empty() {
        return false;
    }
    let bytes = key.as_bytes();
    bytes[0].is_ascii_uppercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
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
                field_count INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL
            );",
        )
        .map_err(|e| format!("failed to initialize schema: {e}"))?;

        let has_field_count = {
            let mut stmt = conn
                .prepare("PRAGMA table_info(secrets)")
                .map_err(|e| format!("failed to inspect secrets schema: {e}"))?;
            let cols = stmt
                .query_map([], |row| row.get::<_, String>(1))
                .map_err(|e| format!("failed to read secrets schema: {e}"))?;
            let mut found = false;
            for col in cols {
                if col.map_err(|e| format!("failed to read column name: {e}"))? == "field_count" {
                    found = true;
                    break;
                }
            }
            found
        };

        if !has_field_count {
            conn.execute(
                "ALTER TABLE secrets ADD COLUMN field_count INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(|e| format!("failed to migrate field_count column: {e}"))?;
        }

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

    pub fn count_secrets(&self) -> Result<usize, String> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM secrets", [], |row| row.get(0))
            .map_err(|e| format!("failed to count secrets: {e}"))?;
        Ok(count.max(0) as usize)
    }

    pub fn list_secrets(&self) -> Result<Vec<SecretSummary>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, title, tags, secret_type, field_count, updated_at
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
                let field_count: i64 = row.get(4)?;
                let updated_at: String = row.get(5)?;
                Ok((id, title, tags_raw, secret_type_raw, field_count, updated_at))
            })
            .map_err(|e| format!("failed to query secrets: {e}"))?;

        let mut results = Vec::new();
        for row in rows {
            let (id, title, tags_raw, secret_type_raw, field_count, updated_at) =
                row.map_err(|e| format!("failed to read secret row: {e}"))?;
            let tags: Vec<String> = serde_json::from_str(&tags_raw)
                .map_err(|e| format!("invalid tags json: {e}"))?;
            let secret_type = SecretType::from_db(&secret_type_raw)?;
            results.push(SecretSummary {
                id,
                title,
                tags,
                secret_type,
                field_count: field_count.max(0) as usize,
                updated_at,
            });
        }
        Ok(results)
    }

    pub fn get_secret(&self, id: &str, key: &[u8; 32]) -> Result<SecretDetail, String> {
        let row = self
            .conn
            .query_row(
                "SELECT id, title, tags, secret_type, encrypted_payload, nonce, field_count, updated_at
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
                        row.get::<_, i64>(6)?,
                        row.get::<_, String>(7)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| format!("failed to query secret: {e}"))?
            .ok_or_else(|| format!("secret not found: {id}"))?;

        let (id, title, tags_raw, secret_type_raw, encrypted_payload, nonce, field_count, updated_at) = row;
        let tags: Vec<String> =
            serde_json::from_str(&tags_raw).map_err(|e| format!("invalid tags json: {e}"))?;
        let secret_type = SecretType::from_db(&secret_type_raw)?;
        let decrypted = decrypt_secret(key, &encrypted_payload, &nonce)?;

        Ok(SecretDetail {
            id,
            title,
            tags,
            secret_type,
            field_count: field_count.max(0) as usize,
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
        let secret_type = detect_secret_type(&input.secret);
        let field_count = count_structured_fields(&input.secret);
        let tags_json = serde_json::to_string(&input.tags)
            .map_err(|e| format!("failed to serialize tags: {e}"))?;
        let (encrypted_payload, nonce) = encrypt_secret(key, &input.secret)?;
        let updated_at = Utc::now().to_rfc3339();

        self.conn
            .execute(
                "INSERT INTO secrets (id, title, tags, secret_type, encrypted_payload, nonce, field_count, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    id,
                    input.title,
                    tags_json,
                    secret_type.as_str(),
                    encrypted_payload,
                    nonce,
                    field_count as i64,
                    updated_at
                ],
            )
            .map_err(|e| format!("failed to insert secret: {e}"))?;

        Ok(SecretSummary {
            id,
            title: input.title.clone(),
            tags: input.tags.clone(),
            secret_type,
            field_count,
            updated_at,
        })
    }

    pub fn update_secret(
        &self,
        input: &UpdateSecretInput,
        key: &[u8; 32],
    ) -> Result<SecretSummary, String> {
        let secret_type = detect_secret_type(&input.secret);
        let field_count = count_structured_fields(&input.secret);
        let tags_json = serde_json::to_string(&input.tags)
            .map_err(|e| format!("failed to serialize tags: {e}"))?;
        let (encrypted_payload, nonce) = encrypt_secret(key, &input.secret)?;
        let updated_at = Utc::now().to_rfc3339();

        let affected = self
            .conn
            .execute(
                "UPDATE secrets
                 SET title = ?1, tags = ?2, secret_type = ?3, encrypted_payload = ?4, nonce = ?5, field_count = ?6, updated_at = ?7
                 WHERE id = ?8",
                params![
                    input.title,
                    tags_json,
                    secret_type.as_str(),
                    encrypted_payload,
                    nonce,
                    field_count as i64,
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
            secret_type,
            field_count,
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

    pub fn delete_secrets(&mut self, ids: &[String]) -> Result<usize, String> {
        if ids.is_empty() {
            return Ok(0);
        }
        let tx = self
            .conn
            .transaction()
            .map_err(|e| format!("failed to start delete_secrets transaction: {e}"))?;
        let mut total = 0usize;
        {
            let mut stmt = tx
                .prepare("DELETE FROM secrets WHERE id = ?1")
                .map_err(|e| format!("failed to prepare delete_secrets: {e}"))?;
            for id in ids {
                let affected = stmt
                    .execute(params![id])
                    .map_err(|e| format!("failed to delete secret {id}: {e}"))?;
                total += affected;
            }
        }
        tx.commit()
            .map_err(|e| format!("failed to commit delete_secrets transaction: {e}"))?;
        Ok(total)
    }

    pub fn change_master_password(
        &mut self,
        current_password: &str,
        new_password: &str,
    ) -> Result<Zeroizing<[u8; 32]>, String> {
        if new_password.trim().len() < 4 {
            return Err("Mật khẩu mới phải có ít nhất 4 ký tự".to_string());
        }
        let meta = self
            .get_meta()?
            .ok_or_else(|| "vault is not initialized".to_string())?;
        let old_key = derive_key_from_b64_salt(current_password, &meta.salt)?;
        if !verify_key(&old_key, &meta.verify_token, &meta.verify_nonce) {
            return Err("Mật khẩu hiện tại không đúng".to_string());
        }

        let new_salt = generate_salt_b64();
        let new_key = derive_key_from_b64_salt(new_password, &new_salt)?;
        let (new_verify_token, new_verify_nonce) = create_verification_token(&new_key)?;
        let now = Utc::now().to_rfc3339();

        let tx = self
            .conn
            .transaction()
            .map_err(|e| format!("failed to start transaction: {e}"))?;

        let rows: Vec<(String, String, String)> = {
            let mut stmt = tx
                .prepare("SELECT id, encrypted_payload, nonce FROM secrets")
                .map_err(|e| format!("failed to prepare re-encrypt query: {e}"))?;
            let mapped = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .map_err(|e| format!("failed to query secrets for re-encryption: {e}"))?;
            let mut collected = Vec::new();
            for item in mapped {
                collected.push(item.map_err(|e| format!("failed to read row: {e}"))?);
            }
            collected
        };

        for (id, encrypted_payload, nonce) in rows {
            let plaintext = decrypt_secret(&old_key, &encrypted_payload, &nonce)?;
            let (new_payload, new_nonce) = encrypt_secret(&new_key, plaintext.as_str())?;
            tx.execute(
                "UPDATE secrets SET encrypted_payload = ?1, nonce = ?2, updated_at = ?3 WHERE id = ?4",
                params![new_payload, new_nonce, now, id],
            )
            .map_err(|e| format!("failed to update re-encrypted secret: {e}"))?;
        }

        tx.execute(
            "UPDATE vault_meta SET salt = ?1, verify_token = ?2, verify_nonce = ?3, updated_at = ?4 WHERE id = 1",
            params![new_salt, new_verify_token, new_verify_nonce, now],
        )
        .map_err(|e| format!("failed to update vault_meta: {e}"))?;

        tx.commit()
            .map_err(|e| format!("failed to commit password change: {e}"))?;

        Ok(new_key)
    }
}

pub fn validate_backup_db(path: &Path) -> Result<(), String> {
    if !path.exists() || !path.is_file() {
        return Err("Tệp sao lưu không tồn tại".to_string());
    }
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| "Tệp được chọn không phải cơ sở dữ liệu SnapKey hợp lệ".to_string())?;
    let meta_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM vault_meta WHERE id = 1", [], |row| {
            row.get(0)
        })
        .map_err(|_| "Tệp sao lưu thiếu bảng vault_meta hợp lệ".to_string())?;
    if meta_count != 1 {
        return Err("Tệp sao lưu chưa được khởi tạo Vault hợp lệ".to_string());
    }
    let _secrets_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM secrets", [], |row| row.get(0))
        .map_err(|_| "Tệp sao lưu thiếu bảng secrets hợp lệ".to_string())?;
    Ok(())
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
    use crate::crypto::{
        create_verification_token, derive_key_from_b64_salt, generate_salt_b64, verify_key,
    };

    fn temp_db_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("snapkey_test_{name}_{}.db", cuid2::create_id()))
    }

    #[test]
    fn detect_secret_type_classifies_all_variants() {
        assert_eq!(
            detect_secret_type("postgresql://user:pass@localhost:5432/app"),
            SecretType::ConnectionString
        );
        assert_eq!(
            detect_secret_type("Server=10.0.0.1;Database=prod;User Id=sa;Password=123"),
            SecretType::ConnectionString
        );
        assert_eq!(
            detect_secret_type("OPENAI_API_KEY=sk-123456\nOPENAI_MODEL=gpt-4o-mini"),
            SecretType::Env
        );
        assert_eq!(
            detect_secret_type("API_TOKEN=abc123"),
            SecretType::Env
        );
        assert_eq!(
            detect_secret_type("ssh root@192.168.1.49 -p 2222"),
            SecretType::Note
        );
        assert_eq!(
            detect_secret_type("line one\nline two"),
            SecretType::Note
        );
        assert_eq!(
            detect_secret_type("FgDev#2026!AvinaNet"),
            SecretType::Password
        );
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
                    secret: "postgres://admin:topsecret@10.0.0.5:5432/prod".to_string(),
                },
                &unlocked_key,
            )
            .unwrap();
        assert!(cuid2::is_cuid2(&created.id));
        assert_eq!(created.secret_type, SecretType::ConnectionString);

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
    fn change_master_password_reencrypts_all_secrets_atomically() {
        let path = temp_db_path("rekey");
        let mut db = VaultDb::open(&path).unwrap();
        let salt = generate_salt_b64();
        let old_key = derive_key_from_b64_salt("OldMaster!1", &salt).unwrap();
        let (verify_token, verify_nonce) = create_verification_token(&old_key).unwrap();
        db.init_meta(&salt, &verify_token, &verify_nonce).unwrap();

        let created = db
            .create_secret(
                &CreateSecretInput {
                    title: "OpenAI".to_string(),
                    tags: vec!["ai".to_string()],
                    secret: "OPENAI_API_KEY=sk-secret-value-123".to_string(),
                },
                &old_key,
            )
            .unwrap();

        assert!(db
            .change_master_password("WrongOldPass", "NewMaster!2")
            .is_err());

        let new_key = db
            .change_master_password("OldMaster!1", "NewMaster!2")
            .unwrap();

        let meta = db.get_meta().unwrap().unwrap();
        assert!(!verify_key(
            &derive_key_from_b64_salt("OldMaster!1", &meta.salt).unwrap(),
            &meta.verify_token,
            &meta.verify_nonce
        ));
        assert!(verify_key(&new_key, &meta.verify_token, &meta.verify_nonce));

        let detail = db.get_secret(&created.id, &new_key).unwrap();
        assert_eq!(detail.secret, "OPENAI_API_KEY=sk-secret-value-123");

        drop(db);
        let raw_bytes = std::fs::read(&path).unwrap();
        let leaked = raw_bytes
            .windows(b"sk-secret-value-123".len())
            .any(|w| w == b"sk-secret-value-123");
        assert!(!leaked);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn validate_backup_db_accepts_valid_and_rejects_invalid() {
        let valid_path = temp_db_path("valid_bak");
        {
            let db = VaultDb::open(&valid_path).unwrap();
            let salt = generate_salt_b64();
            let key = derive_key_from_b64_salt("Pass!1234", &salt).unwrap();
            let (vt, vn) = create_verification_token(&key).unwrap();
            db.init_meta(&salt, &vt, &vn).unwrap();
        }
        assert!(validate_backup_db(&valid_path).is_ok());

        let invalid_path = temp_db_path("invalid_bak");
        std::fs::write(&invalid_path, b"not a sqlite database").unwrap();
        assert!(validate_backup_db(&invalid_path).is_err());

        let _ = std::fs::remove_file(&valid_path);
        let _ = std::fs::remove_file(&invalid_path);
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

    #[test]
    fn delete_secrets_removes_multiple_atomically() {
        let path = temp_db_path("bulk_delete");
        let mut db = VaultDb::open(&path).unwrap();
        let salt = generate_salt_b64();
        let key = derive_key_from_b64_salt("BulkPass!2026", &salt).unwrap();
        let (verify_token, verify_nonce) = create_verification_token(&key).unwrap();
        db.init_meta(&salt, &verify_token, &verify_nonce).unwrap();

        let s1 = db
            .create_secret(
                &CreateSecretInput {
                    title: "One".to_string(),
                    tags: vec![],
                    secret: "pass1".to_string(),
                },
                &key,
            )
            .unwrap();
        let s2 = db
            .create_secret(
                &CreateSecretInput {
                    title: "Two".to_string(),
                    tags: vec![],
                    secret: "pass2".to_string(),
                },
                &key,
            )
            .unwrap();
        let s3 = db
            .create_secret(
                &CreateSecretInput {
                    title: "Three".to_string(),
                    tags: vec![],
                    secret: "pass3".to_string(),
                },
                &key,
            )
            .unwrap();

        let deleted = db.delete_secrets(&[s1.id, s3.id]).unwrap();
        assert_eq!(deleted, 2);
        let remaining = db.list_secrets().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, s2.id);

        drop(db);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn count_structured_fields_handles_edge_cases() {
        assert_eq!(
            count_structured_fields("postgresql://avina:p@ss@10.0.0.1:5432/db?sslmode=require"),
            0
        );
        assert_eq!(
            count_structured_fields("Server=10.0.0.1;Database=Prod;User Id=sa;Password=123;"),
            0
        );
        assert_eq!(
            count_structured_fields("https://vpn.avina.vn:443/login"),
            0
        );
        assert_eq!(
            count_structured_fields(
                "url: https://vpn.avina.vn:443/login\nuser: ngocnv\npass: P@ss:123/xyz=9"
            ),
            3
        );
        assert_eq!(
            count_structured_fields(
                "# OpenAI internal\nOPENAI_API_KEY=sk-proj-123=456\nOPENAI_ORG_ID=org-avina"
            ),
            2
        );
        assert_eq!(
            count_structured_fields("Tài khoản: ngocnv\nMật khẩu: Abc#123"),
            2
        );
        assert_eq!(
            count_structured_fields("{\"host\": \"10.0.0.1\",\n\"pass\": \"123\"}"),
            0
        );
        assert_eq!(
            count_structured_fields(
                "-----BEGIN OPENSSH PRIVATE KEY-----\nabc123\n-----END OPENSSH PRIVATE KEY-----"
            ),
            0
        );
        assert_eq!(
            count_structured_fields("user: ngocnv\nThis is a freeform line without separator"),
            0
        );
    }
}
