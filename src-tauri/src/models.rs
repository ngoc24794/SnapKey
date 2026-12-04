use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretType {
    Password,
    ConnectionString,
    Env,
    Note,
}

impl SecretType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SecretType::Password => "password",
            SecretType::ConnectionString => "connection_string",
            SecretType::Env => "env",
            SecretType::Note => "note",
        }
    }

    pub fn from_db(value: &str) -> Result<Self, String> {
        match value {
            "password" => Ok(SecretType::Password),
            "connection_string" => Ok(SecretType::ConnectionString),
            "env" => Ok(SecretType::Env),
            "note" => Ok(SecretType::Note),
            other => Err(format!("invalid secret_type: {other}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub initialized: bool,
    pub unlocked: bool,
    pub is_dev: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretSummary {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub secret_type: SecretType,
    pub field_count: usize,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretDetail {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub secret_type: SecretType,
    pub field_count: usize,
    pub updated_at: String,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSecretInput {
    pub title: String,
    pub tags: Vec<String>,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSecretInput {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub secret: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub global_hotkey: String,
    pub theme: ThemeMode,
    pub clipboard_clear_secs: u64,
    pub auto_lock_mins: u64,
    pub start_with_windows: bool,
    pub last_backup_at: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            global_hotkey: "Alt+Space".to_string(),
            theme: ThemeMode::Dark,
            clipboard_clear_secs: 20,
            auto_lock_mins: 15,
            start_with_windows: false,
            last_backup_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultInfo {
    pub vault_path: String,
    pub secret_count: usize,
    pub file_size_bytes: u64,
    pub last_backup_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupFileInfo {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
}
