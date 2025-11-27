use anyhow::Result;
use base64::{Engine as _, engine::general_purpose};
use chrono;
use log::debug;

use super::config::{SupabaseClaims, SupabaseConfig};

/// Custom error types for authentication
#[derive(Debug)]
pub enum AuthError {
    InvalidToken,
    TokenExpired,
    InvalidIssuer,
    NetworkError,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::InvalidToken => write!(f, "Invalid token"),
            AuthError::TokenExpired => write!(f, "Token expired"),
            AuthError::InvalidIssuer => write!(f, "Invalid token issuer"),
            AuthError::NetworkError => write!(f, "Network error"),
        }
    }
}

impl std::error::Error for AuthError {}

/// Supabase JWT authentication
pub struct SupabaseAuth {
    config: SupabaseConfig,
}

impl SupabaseAuth {
    pub fn new(config: SupabaseConfig) -> Self {
        Self { config }
    }

    /// Validate Supabase JWT token using Supabase API
    pub async fn validate_token(&self, token: &str) -> Result<SupabaseClaims, AuthError> {
        // First decode and validate basic JWT structure
        let claims = decode_jwt_payload::<SupabaseClaims>(token)?;
        
        // Validate issuer
        if !claims.iss.starts_with(&self.config.project_url) {
            return Err(AuthError::InvalidIssuer);
        }

        // Check expiration
        let now = chrono::Utc::now().timestamp();
        if claims.exp < now {
            return Err(AuthError::TokenExpired);
        }

        // Validate token with Supabase API
        self.validate_with_supabase_api(token).await?;

        Ok(claims)
    }

    /// Validate JWT token by calling Supabase user API
    async fn validate_with_supabase_api(&self, token: &str) -> Result<(), AuthError> {
        use std::time::Duration;
        
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| AuthError::NetworkError)?;

        let url = format!("{}/auth/v1/user", self.config.project_url);
        
        debug!("Validating token with Supabase API at: {}", url);
        
        let response = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .header("apikey", &self.config.anon_key)
            .send()
            .await
            .map_err(|e| {
                log::warn!("Network error validating token with Supabase (may be temporary): {}", e);
                AuthError::NetworkError
            })?;

        let status = response.status();
        let response_body = response.text().await.unwrap_or_default();
        
        debug!("Supabase validation response: {} - {}", status, response_body);

        if status.is_success() {
            debug!("Token validated successfully with Supabase API");
            Ok(())
        } else {
            log::warn!("Token validation failed: {} - {}", status, response_body);
            Err(AuthError::InvalidToken)
        }
    }
}

/// Decode JWT payload without verification
fn decode_jwt_payload<T: serde::de::DeserializeOwned>(token: &str) -> Result<T, AuthError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AuthError::InvalidToken);
    }

    let payload_b64 = parts[1];
    let payload_bytes = general_purpose::URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| AuthError::InvalidToken)?;
    
    let payload: T = serde_json::from_slice(&payload_bytes)
        .map_err(|_| AuthError::InvalidToken)?;
        
    Ok(payload)
}

/// Get user ID from Supabase claims
pub fn get_supabase_user_id(claims: &SupabaseClaims) -> String {
    claims.sub.clone()
}

/// Validate Supabase JWT token
pub async fn validate_supabase_jwt_token(token: &str, config: &SupabaseConfig) -> Result<SupabaseClaims, AuthError> {
    debug!("Validating JWT token with Supabase");
    let supabase_auth = SupabaseAuth::new(config.clone());
    let claims = supabase_auth.validate_token(token).await?;
    debug!("JWT validation successful for user_id={}", claims.sub);
    Ok(claims)
}

/// Validate JWT token from query parameter (for WebSocket connections)
#[allow(dead_code)]
pub async fn validate_jwt_token_from_query(token: &str) -> Result<SupabaseClaims, AuthError> {
    // Decode and validate basic JWT structure
    let claims = decode_jwt_payload::<SupabaseClaims>(token)?;
    
    // Check expiration
    let now = chrono::Utc::now().timestamp();
    if claims.exp < now {
        return Err(AuthError::TokenExpired);
    }
    
    Ok(claims)
}

