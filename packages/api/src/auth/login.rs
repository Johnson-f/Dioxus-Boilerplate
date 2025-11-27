use dioxus::prelude::*;
use crate::auth::types::AuthResponse;
use serde_json::json;

/// Sign in an existing user
#[post("/api/auth/login")]
pub async fn login(email: String, password: String) -> Result<AuthResponse, ServerFnError> {
    // Load .env file if it exists (only runs on server)
    dotenvy::dotenv().ok();
    
    let project_url = std::env::var("SUPABASE_URL")
        .map_err(|_| ServerFnError::new("SUPABASE_URL environment variable not set"))?;
    let anon_key = std::env::var("SUPABASE_ANON_KEY")
        .map_err(|_| ServerFnError::new("SUPABASE_ANON_KEY environment variable not set"))?;

    let client = reqwest::Client::new();
    let url = format!("{}/auth/v1/token?grant_type=password", project_url);

    let body = json!({
        "email": email,
        "password": password
    });

    let response = client
        .post(&url)
        .header("apikey", &anon_key)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| ServerFnError::new(format!("Network error: {}", e)))?;

    let status = response.status();

    if status.is_success() {
        let auth_response: AuthResponse = response
            .json()
            .await
            .map_err(|e| ServerFnError::new(format!("Failed to parse response: {}", e)))?;

        Ok(auth_response)
    } else {
        let status_code = response.status().as_u16();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());

        // Parse error based on status code
        let error_msg = match status_code {
            400 => {
                if error_text.contains("Email not confirmed") {
                    "Email not confirmed. Please confirm your email before signing in."
                } else {
                    "Invalid email or password"
                }
            }
            401 => "Invalid email or password",
            _ => &error_text,
        };

        Err(ServerFnError::new(error_msg.to_string()))
    }
}

