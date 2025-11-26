//! Turso integration module for Rust backend
//! 
//! This module provides database connection, user database management
//! for a multi-tenant system where each user gets their own Turso database.

pub mod schema;
pub mod auth;
pub mod client;
pub mod config;

// Re-export commonly used items
pub use auth::{
    get_supabase_user_id,
    validate_supabase_jwt_token,
    validate_jwt_token_from_query,
    AuthError,
};
pub use client::TursoClient;
pub use config::{TursoConfig, SupabaseClaims};

use std::sync::Arc;

/// Application state containing Turso configuration and connections
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<TursoConfig>,
    pub turso_client: Arc<TursoClient>,
}

impl AppState {
    /// Initialize application state with Turso connections
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Load configuration from environment
        let config = Arc::new(TursoConfig::from_env()?);
        
        // Initialize Turso client
        let turso_client = Arc::new(TursoClient::new((*config).clone()).await?);

        Ok(Self {
            config,
            turso_client,
        })
    }

    /// Get user database connection for a specific user
    pub async fn get_user_db_connection(&self, user_id: &str) -> Result<Option<libsql::Connection>, Box<dyn std::error::Error>> {
        Ok(self.turso_client.get_user_database_connection(user_id).await?)
    }

    /// Health check for all services
    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Check registry database connection
        self.turso_client.health_check().await?;
        
        log::info!("All services healthy (Turso)");
        Ok(())
    }
}

