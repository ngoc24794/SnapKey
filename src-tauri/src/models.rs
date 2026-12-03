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
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretDetail {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub secret_type: SecretType,
    pub updated_at: String,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSecretInput {
    pub title: String,
    pub tags: Vec<String>,
    pub secret_type: SecretType,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSecretInput {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub secret_type: SecretType,
    pub secret: String,
}
