use dioxus::prelude::*;

use ui::{AuthProvider, Navbar, TAILWIND_CSS};
use views::{Blog, Home, Login, Signup};

mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(WebNavbar)]
    #[route("/")]
    Home {},
    #[route("/blog/:id")]
    Blog { id: i32 },
    #[route("/login")]
    Login {},
    #[route("/signup")]
    Signup {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    // Load environment variables from .env file
    // This works on both server and client (client will use build-time env vars)
    dotenvy::dotenv().ok();
    
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // Get Supabase configuration from environment variables
    // Try runtime env vars first (works on server), fall back to build-time (works on client)
    let supabase_url = std::env::var("SUPABASE_URL").ok()
        .or_else(|| std::option_env!("SUPABASE_URL").map(|s| s.to_string()))
        .unwrap_or_else(|| "https://your-project.supabase.co".to_string());
    let supabase_anon_key = std::env::var("SUPABASE_ANON_KEY").ok()
        .or_else(|| std::option_env!("SUPABASE_ANON_KEY").map(|s| s.to_string()))
        .unwrap_or_else(|| "your-anon-key".to_string());

    rsx! {
        // Global app resources
        document::Link { rel: "icon", href: FAVICON }
        // document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        AuthProvider {
            project_url: supabase_url,
            anon_key: supabase_anon_key,
            Router::<Route> {}
        }
    }
}

/// A web-specific Router around the shared `Navbar` component
/// which allows us to use the web-specific `Route` enum.
#[component]
fn WebNavbar() -> Element {
    let auth = ui::use_auth();
    let navigator = use_navigator();

    rsx! {
        Navbar {
            Link {
                to: Route::Home {},
                class: "text-white mr-5 no-underline transition-colors duration-200 ease-in-out hover:text-[#91a4d2] cursor-pointer",
                "Home"
            }
            Link {
                to: Route::Blog { id: 1 },
                class: "text-white mr-5 no-underline transition-colors duration-200 ease-in-out hover:text-[#91a4d2] cursor-pointer",
                "Blog"
            }
            if (auth.is_authenticated)() {
                if let Some(user) = (auth.user)() {
                    span {
                        class: "text-white mr-5",
                        if let Some(email) = user.email {
                            "{email}"
                        } else {
                            "User"
                        }
                    }
                }
                button {
                    class: "text-white mr-5 no-underline transition-colors duration-200 ease-in-out hover:text-[#91a4d2] cursor-pointer bg-transparent border-none",
                    onclick: move |_| {
                        auth.logout().ok();
                        navigator.go_back();
                    },
                    "Logout"
                }
            } else {
                Link {
                    to: Route::Login {},
                    class: "text-white mr-5 no-underline transition-colors duration-200 ease-in-out hover:text-[#91a4d2] cursor-pointer",
                    "Login"
                }
                Link {
                    to: Route::Signup {},
                    class: "text-white mr-5 no-underline transition-colors duration-200 ease-in-out hover:text-[#91a4d2] cursor-pointer",
                    "Sign Up"
                }
            }
        }

        Outlet::<Route> {}
    }
}
