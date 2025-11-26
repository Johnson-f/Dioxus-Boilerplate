use actix_web::{
    web::{self, Data, Json},
    HttpRequest, Result as ActixResult,
};
use serde::Serialize;

use crate::Turso::{
    AppState,
    get_supabase_user_id,
    SupabaseClaims,
    TursoClient,
};

/// API Response wrapper
#[derive(Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    message: Option<String>,
}

impl<T> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    fn error(message: &str) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            data: None,
            message: Some(message.to_string()),
        }
    }
}

/// Initialize user database - called when user signs in or logs in
/// This ensures the user has a database created for them
pub async fn initialize_database(
    app_state: Data<AppState>,
    req: HttpRequest,
) -> ActixResult<Json<ApiResponse<serde_json::Value>>> {
    // Extract user information from JWT claims
    let (user_id, email) = {
        let extensions = req.extensions();
        if let Some(supabase_claims) = extensions.get::<SupabaseClaims>() {
            let user_id = get_supabase_user_id(supabase_claims);
            let email = supabase_claims.email.clone().unwrap_or_else(|| {
                format!("{}@unknown.com", user_id)
            });
            (user_id, email)
        } else {
            return Err(actix_web::error::ErrorUnauthorized(
                "No authentication claims found"
            ));
        }
    };

    log::info!("Initializing database for user: {} ({})", user_id, email);

    // Check if user database already exists
    match app_state.turso_client.get_user_database(&user_id).await {
        Ok(Some(user_db)) => {
            // Database already exists, return existing info
            log::info!("Database already exists for user: {}", user_id);
            let response = serde_json::json!({
                "user_id": user_db.user_id,
                "email": user_db.email,
                "database_name": user_db.db_name,
                "database_url": user_db.db_url,
                "created_at": user_db.created_at,
                "updated_at": user_db.updated_at,
                "initialized": true,
                "already_existed": true,
            });
            Ok(Json(ApiResponse::success(response)))
        }
        Ok(None) => {
            // Database doesn't exist, create it
            log::info!("Creating new database for user: {}", user_id);
            match app_state.turso_client.create_user_database(&user_id, &email).await {
                Ok(user_db) => {
                    log::info!("Successfully created database for user: {}", user_id);
                    let response = serde_json::json!({
                        "user_id": user_db.user_id,
                        "email": user_db.email,
                        "database_name": user_db.db_name,
                        "database_url": user_db.db_url,
                        "created_at": user_db.created_at,
                        "updated_at": user_db.updated_at,
                        "initialized": true,
                        "already_existed": false,
                    });
                    Ok(Json(ApiResponse::success(response)))
                }
                Err(e) => {
                    log::error!("Failed to create database for user {}: {}", user_id, e);
                    Err(actix_web::error::ErrorInternalServerError(format!(
                        "Failed to create database: {}",
                        e
                    )))
                }
            }
        }
        Err(e) => {
            log::error!("Error checking user database for {}: {}", user_id, e);
            Err(actix_web::error::ErrorInternalServerError(format!(
                "Database error: {}",
                e
            )))
        }
    }
}

/// Get user database information
pub async fn get_user_database_info(
    app_state: Data<AppState>,
    req: HttpRequest,
) -> ActixResult<Json<ApiResponse<serde_json::Value>>> {
    // Extract user_id from JWT claims
    let user_id = {
        let extensions = req.extensions();
        if let Some(supabase_claims) = extensions.get::<SupabaseClaims>() {
            get_supabase_user_id(supabase_claims)
        } else {
            return Err(actix_web::error::ErrorUnauthorized(
                "No authentication claims found"
            ));
        }
    };

    // Get user database entry from registry
    match app_state.turso_client.get_user_database(&user_id).await {
        Ok(Some(user_db)) => {
            let response = serde_json::json!({
                "user_id": user_db.user_id,
                "email": user_db.email,
                "database_name": user_db.db_name,
                "database_url": user_db.db_url,
                "created_at": user_db.created_at,
                "updated_at": user_db.updated_at,
            });
            Ok(Json(ApiResponse::success(response)))
        }
        Ok(None) => {
            let response = serde_json::json!({
                "message": "Database not initialized. Call /api/users/initialize to create it.",
                "user_id": user_id,
            });
            Ok(Json(ApiResponse::error("Database not found")))
        }
        Err(e) => {
            log::error!("Error getting user database for {}: {}", user_id, e);
            Err(actix_web::error::ErrorInternalServerError(format!(
                "Database error: {}",
                e
            )))
        }
    }
}

/// Configure user routes
pub fn configure_user_routes(cfg: &mut web::ServiceConfig) {
    log::info!("Configuring user routes");
    cfg.service(
        web::scope("/api/users")
            .route("/initialize", web::post().to(initialize_database))
            .route("/info", web::get().to(get_user_database_info))
    );
}

