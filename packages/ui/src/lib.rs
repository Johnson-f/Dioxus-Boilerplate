//! This crate contains all shared UI for the workspace.

mod hero;
pub use hero::Hero;

mod navbar;
pub use navbar::Navbar;

mod echo;
pub use echo::Echo;

pub mod auth;
pub use auth::{AuthProvider, LoginForm, SignupForm, use_auth};

// Export Tailwind CSS asset
pub const TAILWIND_CSS: dioxus::prelude::Asset = dioxus::prelude::asset!("/tailwind.css");
