use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rand::rngs::OsRng;
use rand::RngCore;
use zeroize::Zeroizing;

pub const VERIFY_CONSTANT: &str = "SNAPKEY_VAULT_VERIFY_V1";

pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    salt
}

pub fn generate_salt_b64() -> String {
    STANDARD.encode(generate_salt())
}

pub fn derive_key(password: &str, salt: &[u8]) -> Result<Zeroizing<[u8; 32]>, String> {
    let params = Params::default();
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(|e| format!("key derivation failed: {e}"))?;
    Ok(key)
}

pub fn derive_key_from_b64_salt(
    password: &str,
    salt_b64: &str,
) -> Result<Zeroizing<[u8; 32]>, String> {
    let salt = STANDARD
        .decode(salt_b64)
        .map_err(|e| format!("invalid salt encoding: {e}"))?;
    derive_key(password, &salt)
}

pub fn encrypt_secret(key: &[u8; 32], plaintext: &str) -> Result<(String, String), String> {
    let cipher =
        Aes256Gcm::new_from_slice(key).map_err(|e| format!("cipher init failed: {e}"))?;
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("encryption failed: {e}"))?;
    Ok((STANDARD.encode(ciphertext), STANDARD.encode(nonce_bytes)))
}

pub fn decrypt_secret(
    key: &[u8; 32],
    ciphertext_b64: &str,
    nonce_b64: &str,
) -> Result<Zeroizing<String>, String> {
    let ciphertext = STANDARD
        .decode(ciphertext_b64)
        .map_err(|e| format!("invalid ciphertext encoding: {e}"))?;
    let nonce_bytes = STANDARD
        .decode(nonce_b64)
        .map_err(|e| format!("invalid nonce encoding: {e}"))?;
    if nonce_bytes.len() != 12 {
        return Err("invalid nonce length".to_string());
    }
    let cipher =
        Aes256Gcm::new_from_slice(key).map_err(|e| format!("cipher init failed: {e}"))?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let plaintext_bytes = Zeroizing::new(
        cipher
            .decrypt(nonce, ciphertext.as_ref())
            .map_err(|_| "decryption failed".to_string())?,
    );
    let plaintext = String::from_utf8(plaintext_bytes.to_vec())
        .map_err(|e| format!("invalid utf8 plaintext: {e}"))?;
    Ok(Zeroizing::new(plaintext))
}

pub fn create_verification_token(key: &[u8; 32]) -> Result<(String, String), String> {
    encrypt_secret(key, VERIFY_CONSTANT)
}

pub fn verify_key(
    key: &[u8; 32],
    verify_token_b64: &str,
    verify_nonce_b64: &str,
) -> bool {
    match decrypt_secret(key, verify_token_b64, verify_nonce_b64) {
        Ok(decrypted) => decrypted.as_str() == VERIFY_CONSTANT,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_decrypt_roundtrip_succeeds() {
        let salt = generate_salt();
        let key = derive_key("CorrectMasterPass!2026", &salt).unwrap();
        let plaintext = "postgresql://user:pass@localhost:5432/snapkey";
        let (ciphertext, nonce) = encrypt_secret(&key, plaintext).unwrap();
        assert_ne!(ciphertext, plaintext);
        let decrypted = decrypt_secret(&key, &ciphertext, &nonce).unwrap();
        assert_eq!(decrypted.as_str(), plaintext);
    }

    #[test]
    fn decrypt_with_wrong_key_fails() {
        let salt = generate_salt();
        let key_right = derive_key("RightPassword123", &salt).unwrap();
        let key_wrong = derive_key("WrongPassword123", &salt).unwrap();
        let (ciphertext, nonce) = encrypt_secret(&key_right, "secret-value").unwrap();
        assert!(decrypt_secret(&key_wrong, &ciphertext, &nonce).is_err());
    }

    #[test]
    fn verification_token_accepts_right_password_and_rejects_wrong() {
        let salt_b64 = generate_salt_b64();
        let key = derive_key_from_b64_salt("MasterKey#1", &salt_b64).unwrap();
        let (token, nonce) = create_verification_token(&key).unwrap();
        assert!(verify_key(&key, &token, &nonce));

        let wrong_key = derive_key_from_b64_salt("MasterKey#2", &salt_b64).unwrap();
        assert!(!verify_key(&wrong_key, &token, &nonce));
    }
}
