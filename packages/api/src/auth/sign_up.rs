use dioxus::prelude::*;
use crate::auth::types::{AuthResponse, SupabaseUser};
use serde_json::json;

/// Sign up a new user
#[post("/api/auth/signup")]
pub async fn signup(email: String, password: String) -> Result<AuthResponse, ServerFnError> {
    // Load .env file if it exists (only runs on server)
    dotenvy::dotenv().ok();
    
    let project_url = std::env::var("SUPABASE_URL")
        .map_err(|_| ServerFnError::new("SUPABASE_URL environment variable not set"))?;
    let anon_key = std::env::var("SUPABASE_ANON_KEY")
        .map_err(|_| ServerFnError::new("SUPABASE_ANON_KEY environment variable not set"))?;

    let client = reqwest::Client::new();
    let url = format!("{}/auth/v1/signup", project_url);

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
    
    // Read response as text first for debugging
    let response_text = response
        .text()
        .await
        .map_err(|e| ServerFnError::new(format!("Failed to read response: {}", e)))?;

    println!("Supabase response status: {}", status);
    println!("Supabase response body: {}", response_text);

    if status.is_success() {
        // Supabase signup response can be in two formats:
        // 1. Full AuthResponse with tokens (if email confirmation is disabled)
        // 2. Just the user object (if email confirmation is required)
        
        // First, try to parse as full AuthResponse (with tokens)
        if let Ok(auth_response) = serde_json::from_str::<AuthResponse>(&response_text) {
            // Email confirmation disabled - user is logged in immediately
            return Ok(auth_response);
        }
        
        // If that fails, try to parse as just a user object (email confirmation required)
        // Use a flexible deserializer that ignores unknown fields
        let user: SupabaseUser = serde_json::from_str(&response_text)
            .map_err(|e| {
                // If parsing as user also fails, return a helpful error
                ServerFnError::new(format!(
                    "Failed to parse Supabase response. User created but email confirmation required. Error: {}. Raw response: {}",
                    e, response_text
                ))
            })?;
        
        // User was created but email confirmation is required
        // Return error indicating user needs to confirm email
        Err(ServerFnError::new("Please confirm your email before signing in".to_string()))
    } else {
        // Parse error message
        let error_msg = if response_text.contains("already registered") 
            || response_text.contains("already exists") 
            || response_text.contains("User already registered") {
            "User already exists"
        } else {
            &response_text
        };

        Err(ServerFnError::new(error_msg.to_string()))
    }
}