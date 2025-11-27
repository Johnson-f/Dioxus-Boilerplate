use serde::{Deserialize, Serialize};

/// Credentials for authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthCredentials {
    pub email: String,
    pub password: String,
}

/// Supabase user information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupabaseUser {
    pub id: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub user_metadata: Option<serde_json::Value>,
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

/// Authentication error
#[derive(Debug, Clone, PartialEq)]
pub enum AuthError {
    NetworkError(String),
    InvalidCredentials,
    UserAlreadyExists,
    EmailNotConfirmed,
    Other(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            AuthError::InvalidCredentials => write!(f, "Invalid email or password"),
            AuthError::UserAlreadyExists => write!(f, "User already exists"),
            AuthError::EmailNotConfirmed => write!(f, "Please confirm your email before signing in"),
            AuthError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for AuthError {}

/// Authentication state
#[derive(Debug, Clone, PartialEq)]
pub struct AuthState {
    pub is_authenticated: bool,
    pub user: Option<SupabaseUser>,
    pub token: Option<String>,
    pub loading: bool,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            is_authenticated: false,
            user: None,
            token: None,
            loading: false,
        }
    }
}

