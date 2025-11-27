use crate::auth::types::{AuthError, AuthResponse};
use gloo_storage::{LocalStorage, Storage};

const TOKEN_KEY: &str = "supabase_access_token";
const REFRESH_TOKEN_KEY: &str = "supabase_refresh_token";
const USER_KEY: &str = "supabase_user";

/// Supabase authentication client
#[derive(Clone)]
pub struct SupabaseClient {
    #[allow(dead_code)]
    project_url: String,
    #[allow(dead_code)]
    anon_key: String,
}

impl SupabaseClient {
    /// Create a new Supabase client
    pub fn new(project_url: String, anon_key: String) -> Self {
        Self {
            project_url,
            anon_key,
        }
    }

    /// Sign up a new user
    pub async fn signup(&self, email: &str, password: &str) -> Result<AuthResponse, AuthError> {
        // Call server function
        let api_response = api::auth::signup(email.to_string(), password.to_string())
            .await
            .map_err(|e| {
                let error_msg = e.to_string();
                // Convert ServerFnError to AuthError
                if error_msg.contains("User already exists") {
                    AuthError::UserAlreadyExists
                } else if error_msg.contains("Please confirm your email") {
                    AuthError::EmailNotConfirmed
                } else {
                    AuthError::Other(error_msg)
                }
            })?;

        // Convert API types to UI types
        let auth_response = AuthResponse {
            access_token: api_response.access_token,
            refresh_token: api_response.refresh_token,
            expires_in: api_response.expires_in,
            token_type: api_response.token_type,
            user: crate::auth::types::SupabaseUser {
                id: api_response.user.id,
                email: api_response.user.email,
                phone: api_response.user.phone,
                user_metadata: api_response.user.user_metadata,
                app_metadata: api_response.user.app_metadata,
            },
        };

        // Store tokens and user info
        self.store_auth(&auth_response)?;
        Ok(auth_response)
    }

    /// Sign in an existing user
    pub async fn login(&self, email: &str, password: &str) -> Result<AuthResponse, AuthError> {
        // Call server function
        let api_response = api::auth::login(email.to_string(), password.to_string())
            .await
            .map_err(|e| {
                let error_msg = e.to_string();
                // Convert ServerFnError to AuthError
                if error_msg.contains("Email not confirmed") {
                    AuthError::EmailNotConfirmed
                } else if error_msg.contains("Invalid email or password") {
                    AuthError::InvalidCredentials
                } else {
                    AuthError::Other(error_msg)
                }
            })?;

        // Convert API types to UI types
        let auth_response = AuthResponse {
            access_token: api_response.access_token,
            refresh_token: api_response.refresh_token,
            expires_in: api_response.expires_in,
            token_type: api_response.token_type,
            user: crate::auth::types::SupabaseUser {
                id: api_response.user.id,
                email: api_response.user.email,
                phone: api_response.user.phone,
                user_metadata: api_response.user.user_metadata,
                app_metadata: api_response.user.app_metadata,
            },
        };

        // Store tokens and user info
        self.store_auth(&auth_response)?;
        Ok(auth_response)
    }

    /// Sign out the current user
    pub fn logout(&self) -> Result<(), AuthError> {
        LocalStorage::delete(TOKEN_KEY);
        LocalStorage::delete(REFRESH_TOKEN_KEY);
        LocalStorage::delete(USER_KEY);
        Ok(())
    }

    /// Get stored access token
    pub fn get_token() -> Option<String> {
        LocalStorage::get(TOKEN_KEY).ok()
    }

    /// Get stored user
    pub fn get_user() -> Option<crate::auth::types::SupabaseUser> {
        LocalStorage::get(USER_KEY).ok()
    }

    /// Check if user is authenticated (has valid token)
    pub fn is_authenticated() -> bool {
        Self::get_token().is_some()
    }

    /// Store authentication data
    fn store_auth(&self, auth_response: &AuthResponse) -> Result<(), AuthError> {
        LocalStorage::set(TOKEN_KEY, &auth_response.access_token)
            .map_err(|e| AuthError::Other(format!("Failed to store token: {}", e)))?;
        LocalStorage::set(REFRESH_TOKEN_KEY, &auth_response.refresh_token)
            .map_err(|e| AuthError::Other(format!("Failed to store refresh token: {}", e)))?;
        LocalStorage::set(USER_KEY, &auth_response.user)
            .map_err(|e| AuthError::Other(format!("Failed to store user: {}", e)))?;
        Ok(())
    }
}

