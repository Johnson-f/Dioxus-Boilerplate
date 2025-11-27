//! This crate contains all shared fullstack server functions.
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

pub mod auth;

/// Echo the user input on the server.
#[post("/api/echo")]
pub async fn echo(input: String) -> Result<String, ServerFnError> {
    Ok(input)
}

/// Response from backend API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

/// Initialize user database on the backend
#[post("/api/auth/initialize")]
pub async fn initialize_user_database(token: String) -> Result<BackendResponse<serde_json::Value>, ServerFnError> {
    // Load .env file if it exists (only runs on server)
    dotenvy::dotenv().ok();
    
    let backend_url = std::env::var("BACKEND_URL")
        .unwrap_or_else(|_| "http://localhost:9000".to_string());

    let client = reqwest::Client::new();
    let url = format!("{}/api/users/initialize", backend_url);

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .send()
        .await
        .map_err(|e| ServerFnError::new(format!("Network error: {}", e)))?;

    let status = response.status();
    let response_data: BackendResponse<serde_json::Value> = response
        .json()
        .await
        .map_err(|e| ServerFnError::new(format!("Failed to parse response: {}", e)))?;

    if status.is_success() {
        Ok(response_data)
    } else {
        Err(ServerFnError::new(
            response_data.message.unwrap_or_else(|| "Unknown error".to_string())
        ))
    }
}

/// Get user database information from the backend
#[post("/api/auth/user-info")]
pub async fn get_user_info(token: String) -> Result<BackendResponse<serde_json::Value>, ServerFnError> {
    // Load .env file if it exists (only runs on server)
    dotenvy::dotenv().ok();
    
    let backend_url = std::env::var("BACKEND_URL")
        .unwrap_or_else(|_| "http://localhost:9000".to_string());

    let client = reqwest::Client::new();
    let url = format!("{}/api/users/info", backend_url);

    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .send()
        .await
        .map_err(|e| ServerFnError::new(format!("Network error: {}", e)))?;

    let status = response.status();
    let response_data: BackendResponse<serde_json::Value> = response
        .json()
        .await
        .map_err(|e| ServerFnError::new(format!("Failed to parse response: {}", e)))?;

    if status.is_success() {
        Ok(response_data)
    } else {
        Err(ServerFnError::new(
            response_data.message.unwrap_or_else(|| "Unknown error".to_string())
        ))
    }
}
