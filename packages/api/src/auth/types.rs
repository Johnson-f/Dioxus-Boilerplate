use serde::{Deserialize, Serialize};

/// Supabase user information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupabaseUser {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(rename = "user_metadata", default)]
    pub user_metadata: Option<serde_json::Value>,
    #[serde(rename = "app_metadata", default)]
    pub app_metadata: Option<serde_json::Value>,
}

/// Supabase authentication response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    #[serde(rename = "access_token")]
    pub access_token: String,
    #[serde(rename = "refresh_token")]
    pub refresh_token: String,
    #[serde(rename = "expires_in")]
    pub expires_in: Option<i64>,
    #[serde(rename = "token_type")]
    pub token_type: Option<String>,
    pub user: SupabaseUser,
}

/// Supabase signup response (may not include tokens if email confirmation is required)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignupResponse {
    pub user: SupabaseUser,
    #[serde(rename = "access_token")]
    pub access_token: Option<String>,
    #[serde(rename = "refresh_token")]
    pub refresh_token: Option<String>,
    #[serde(rename = "expires_in")]
    pub expires_in: Option<i64>,
    #[serde(rename = "token_type")]
    pub token_type: Option<String>,
}

