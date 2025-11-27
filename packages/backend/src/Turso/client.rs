use anyhow::{Context, Result};
use libsql::{Connection, Database, Builder};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::HashMap;
use log::info;
use chrono;

use super::config::TursoConfig;
use super::schema::initialize_user_database_schema;

/// Turso client for managing user databases
pub struct TursoClient {
    config: TursoConfig,
    registry_db: Database,
    http_client: Client,
}

/// User database registry entry
#[derive(Debug, Serialize, Deserialize)]
pub struct UserDatabaseEntry {
    pub user_id: String,
    pub email: String,
    pub db_name: String,
    pub db_url: String,
    pub db_token: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Turso API response for database creation
#[derive(Debug, Serialize, Deserialize)]
pub struct TursoCreateDbResponse {
    pub database: TursoDatabaseInfo,
}

/// Turso database information
#[derive(Debug, Serialize, Deserialize)]
pub struct TursoDatabaseInfo {
    #[serde(rename = "Name")]
    #[allow(dead_code)]
    pub name: String,
    #[serde(rename = "Hostname")]
    pub hostname: String,
    #[serde(rename = "primaryRegion")]
    #[allow(dead_code)]
    pub primary_region: String,
}

/// Turso API response for token creation
#[derive(Debug, Deserialize)]
pub struct TursoTokenResponse {
    pub jwt: String,
}

impl TursoClient {
    /// Create a new Turso client
    pub async fn new(config: TursoConfig) -> Result<Self> {
        // Connect to the central registry database
        let registry_db = Builder::new_remote(
            config.registry_db_url.clone(),
            config.registry_db_token.clone(),
        )
        .build()
        .await
        .context("Failed to connect to registry database")?;

        let http_client = Client::new();

        // Initialize registry database schema
        let conn = registry_db
            .connect()
            .context("Failed to get registry database connection for migration")?;
        
        // Create user_databases table if it doesn't exist
        conn.execute(
            r#"
            CREATE TABLE IF NOT EXISTS user_databases (
                user_id TEXT PRIMARY KEY,
                email TEXT NOT NULL,
                db_name TEXT UNIQUE NOT NULL,
                db_url TEXT NOT NULL,
                db_token TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )
            "#,
            libsql::params![],
        ).await.context("Failed to create user_databases table")?;
        
        info!("Registry database initialized");

        Ok(Self {
            config,
            registry_db,
            http_client,
        })
    }

    /// Get a connection to the registry database
    pub async fn get_registry_connection(&self) -> Result<Connection> {
        self.registry_db
            .connect()
            .context("Failed to get registry database connection")
    }

    /// Create a new user database in Turso
    pub async fn create_user_database(&self, user_id: &str, email: &str) -> Result<UserDatabaseEntry> {
        info!("Creating database for user: {}", user_id);

        // Create database name (sanitize user_id for Turso requirements)
        // Turso requires: numbers, lowercase letters, and dashes only
        let sanitized_id = user_id
            .to_lowercase()           // Convert to lowercase
            .replace("_", "-");        // Replace underscores with dashes
        let db_name = format!("user-{}", sanitized_id);

        info!("Generated database name: {}", db_name);

        // Create database via Turso API
        let db_info = self.create_database_via_api(&db_name).await?;

        // Create auth token for the database
        let token = self.create_database_token(&db_name).await?;

        // Construct the database URL
        let db_url = format!("libsql://{}", db_info.hostname);

        // Initialize the database schema
        initialize_user_database_schema(&db_url, &token).await?;

        // Create user database entry
        let user_db_entry = UserDatabaseEntry {
            user_id: user_id.to_string(),
            email: email.to_string(),
            db_name: db_name.clone(),
            db_url: db_url.clone(),
            db_token: token,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        // Store in registry
        self.store_user_database_entry(&user_db_entry).await?;

        info!("Successfully created database {} for user {}", db_name, user_id);
        Ok(user_db_entry)
    }

    /// Create database via Turso API
    async fn create_database_via_api(&self, db_name: &str) -> Result<TursoDatabaseInfo> {
        const GROUP_NAME: &str = "users-data";
        
        let url = format!("https://api.turso.tech/v1/organizations/{}/databases", self.config.turso_org);

        let mut payload = HashMap::new();
        payload.insert("name", db_name);
        payload.insert("group", GROUP_NAME);

        let response = self.http_client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.turso_api_token))
            .json(&payload)
            .send()
            .await
            .context("Failed to send database creation request")?;

        let status = response.status();
        let response_text = response.text().await.unwrap_or_default();

        if !status.is_success() {
            // Check if the error is because database already exists
            if response_text.contains("already exists") {
                info!("Database {} already exists, fetching existing info", db_name);
                return self.get_existing_database_info(db_name).await;
            }

            anyhow::bail!("Failed to create database: {}", response_text);
        }

        // Log the response for debugging
        info!("Turso API response: {}", response_text);

        // Try to parse the response
        let create_response: TursoCreateDbResponse = serde_json::from_str(&response_text)
            .map_err(|e| {
                anyhow::anyhow!(
                    "Failed to parse database creation response: {}. Response body: {}",
                    e,
                    response_text
                )
            })?;

        Ok(create_response.database)
    }

    /// Get existing database info from Turso API
    async fn get_existing_database_info(&self, db_name: &str) -> Result<TursoDatabaseInfo> {
        let url = format!(
            "https://api.turso.tech/v1/organizations/{}/databases/{}",
            self.config.turso_org, db_name
        );

        let response = self.http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.config.turso_api_token))
            .send()
            .await
            .context("Failed to get existing database info")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to get existing database info: {}", error_text);
        }

        #[derive(Deserialize)]
        struct GetDbResponse {
            database: TursoDatabaseInfo,
        }

        let db_response: GetDbResponse = response
            .json()
            .await
            .context("Failed to parse existing database response")?;

        Ok(db_response.database)
    }

    /// Create a database token for the given database
    pub async fn create_database_token(&self, db_name: &str) -> Result<String> {
        let url = format!(
            "https://api.turso.tech/v1/organizations/{}/databases/{}/auth/tokens",
            self.config.turso_org, db_name
        );

        let mut payload = HashMap::new();
        payload.insert("expiration", "never");
        payload.insert("authorization", "full-access");

        let response = self.http_client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.turso_api_token))
            .json(&payload)
            .send()
            .await
            .context("Failed to create database token")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to create database token: {}", error_text);
        }

        let token_response: TursoTokenResponse = response
            .json()
            .await
            .context("Failed to parse token response")?;

        Ok(token_response.jwt)
    }

    /// Store user database entry in registry
    async fn store_user_database_entry(&self, entry: &UserDatabaseEntry) -> Result<()> {
        let conn = self.get_registry_connection().await?;

        conn.execute(
            "INSERT OR REPLACE INTO user_databases
             (user_id, email, db_name, db_url, db_token, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
            libsql::params![
                entry.user_id.as_str(),
                entry.email.as_str(),
                entry.db_name.as_str(),
                entry.db_url.as_str(),
                entry.db_token.as_str(),
                entry.created_at.as_str(),
                entry.updated_at.as_str(),
            ],
        ).await.context("Failed to store user database entry")?;

        Ok(())
    }

    /// Get user database entry by user ID
    pub async fn get_user_database(&self, user_id: &str) -> Result<Option<UserDatabaseEntry>> {
        let conn = self.get_registry_connection().await?;

        let mut rows = conn
            .prepare("SELECT user_id, email, db_name, db_url, db_token, created_at, updated_at FROM user_databases WHERE user_id = ?")
            .await
            .context("Failed to prepare query")?
            .query(libsql::params![user_id.to_string()])
            .await
            .context("Failed to execute query")?;

        if let Some(row) = rows.next().await? {
            let entry = UserDatabaseEntry {
                user_id: row.get(0)?,
                email: row.get(1)?,
                db_name: row.get(2)?,
                db_url: row.get(3)?,
                db_token: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            };
            Ok(Some(entry))
        } else {
            Ok(None)
        }
    }

    /// Get user database connection
    pub async fn get_user_database_connection(&self, user_id: &str) -> Result<Option<Connection>> {
        if let Some(entry) = self.get_user_database(user_id).await? {
            let user_db = Builder::new_remote(entry.db_url, entry.db_token)
                .build()
                .await
                .context("Failed to connect to user database")?;

            let conn = user_db.connect().context("Failed to get user database connection")?;
            Ok(Some(conn))
        } else {
            Ok(None)
        }
    }

    /// Health check for registry database
    pub async fn health_check(&self) -> Result<()> {
        let conn = self.get_registry_connection().await?;
        conn.execute("SELECT 1", libsql::params![]).await?;
        Ok(())
    }
}

