use dioxus::prelude::*;
use crate::auth::client::SupabaseClient;
use crate::auth::types::{AuthError, SupabaseUser};

/// Authentication context data
#[derive(Clone, Copy)]
pub struct AuthContextData {
    pub is_authenticated: Signal<bool>,
    pub user: Signal<Option<SupabaseUser>>,
    pub token: Signal<Option<String>>,
    pub loading: Signal<bool>,
}

/// Hook to access authentication context
pub fn use_auth() -> AuthContextData {
    use_context()
}

/// Authentication provider component
#[component]
pub fn AuthProvider(
    project_url: String,
    anon_key: String,
    children: Element,
) -> Element {
    // Store client config in context for later use
    use_context_provider(|| SupabaseClient::new(project_url, anon_key));
    
    // Initialize with default values (server-safe)
    let mut is_authenticated = use_signal(|| false);
    let mut user = use_signal(|| None);
    let mut token = use_signal(|| None);
    let mut loading = use_signal(|| true);

    // Load from localStorage only on client-side
    use_effect(move || {
        spawn(async move {
            #[cfg(target_arch = "wasm32")]
            {
                // These only run in the browser
                is_authenticated.set(SupabaseClient::is_authenticated());
                user.set(SupabaseClient::get_user());
                token.set(SupabaseClient::get_token());
                loading.set(false);
            }
            
            #[cfg(not(target_arch = "wasm32"))]
            {
                // Server-side: just mark as not loading
                loading.set(false);
            }
        });
    });

    let auth_context = AuthContextData {
        is_authenticated,
        user,
        token,
        loading,
    };

    use_context_provider(|| auth_context);

    rsx! {
        {children}
    }
}

/// Authentication actions
impl AuthContextData {
    /// Sign up a new user
    /// Returns Ok(()) on success, or Err(AuthError::EmailNotConfirmed) if email confirmation is required
    pub async fn signup(mut self, email: String, password: String) -> Result<(), AuthError> {
        let client: SupabaseClient = consume_context();
        
        self.loading.set(true);
        
        let result = client.signup(&email, &password).await;
        
        match result {
            Ok(auth_response) => {
                // User created and logged in immediately (email confirmation disabled)
                self.is_authenticated.set(true);
                self.user.set(Some(auth_response.user));
                self.token.set(Some(auth_response.access_token));
                self.loading.set(false);
                Ok(())
            }
            Err(AuthError::EmailNotConfirmed) => {
                // User created but needs to confirm email
                self.loading.set(false);
                Err(AuthError::EmailNotConfirmed)
            }
            Err(e) => {
                self.loading.set(false);
                Err(e)
            }
        }
    }

    /// Sign in an existing user
    pub async fn login(mut self, email: String, password: String) -> Result<(), AuthError> {
        let client: SupabaseClient = consume_context();
        
        self.loading.set(true);
        
        let result = client.login(&email, &password).await;
        
        match result {
            Ok(auth_response) => {
                self.is_authenticated.set(true);
                self.user.set(Some(auth_response.user));
                
                // Clone access token before moving it
                let access_token = auth_response.access_token.clone();
                self.token.set(Some(auth_response.access_token));
                
                // Initialize user database after successful login
                spawn(async move {
                    // Call initialize in the background - errors are non-critical
                    let _ = api::initialize_user_database(access_token).await;
                });
                
                self.loading.set(false);
                Ok(())
            }
            Err(e) => {
                self.loading.set(false);
                Err(e)
            }
        }
    }

    /// Sign out the current user
    pub fn logout(mut self) -> Result<(), AuthError> {
        let client: SupabaseClient = consume_context();
        
        client.logout()?;
        self.is_authenticated.set(false);
        self.user.set(None);
        self.token.set(None);
        Ok(())
    }
}