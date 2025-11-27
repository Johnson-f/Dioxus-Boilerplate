use dioxus::prelude::*;
use crate::auth::context::use_auth;
use crate::auth::types::AuthError;

#[component]
pub fn LoginForm() -> Element {
    let auth = use_auth();
    let mut email = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| false);

    // Shared login logic
    let handle_login = move || {
        // Read loading state first
        if loading() {
            return;
        }
        
        // Clone all values and signals BEFORE spawning
        let email_val = email();
        let password_val = password();
        
        if email_val.is_empty() || password_val.is_empty() {
            return;
        }
        
        let auth_clone = auth;
        let mut loading_clone = loading;
        let mut error_clone = error;
        
        spawn(async move {
            loading_clone.set(true);
            error_clone.set(None);
            let result = auth_clone.login(email_val, password_val).await;
            loading_clone.set(false);
            
            if let Err(e) = result {
                error_clone.set(Some(e.to_string()));
            }
        });
    };

    rsx! {
        div {
            class: "w-[360px] mx-auto mt-12 bg-[#1e222d] p-5 rounded-[10px]",
            h4 {
                class: "m-0 mb-4 text-white",
                "Sign In"
            }
            
            if let Some(err_msg) = error() {
                div {
                    class: "mb-4 p-3 bg-red-900/30 border border-red-500 rounded text-red-200 text-sm",
                    "{err_msg}"
                }
            }

            input {
                class: "border-0 border-b border-white bg-transparent text-white transition-colors outline-none block pb-1.5 w-full mb-4 focus:border-[#6d85c6]",
                r#type: "email",
                placeholder: "Email",
                value: "{email}",
                oninput: move |e| {
                    email.set(e.value());
                    error.set(None);
                },
                disabled: loading(),
            }

            input {
                class: "border-0 border-b border-white bg-transparent text-white transition-colors outline-none block pb-1.5 w-full mb-4 focus:border-[#6d85c6]",
                r#type: "password",
                placeholder: "Password",
                value: "{password}",
                oninput: move |e| {
                    password.set(e.value());
                    error.set(None);
                },
                onkeypress: move |e| {
                    // Use onkeypress instead of onkeydown for better compatibility
                    if e.key() == Key::Enter {
                        handle_login();
                    }
                },
                disabled: loading(),
            }

            button {
                class: "w-full bg-[#6d85c6] text-white py-2 px-4 rounded transition-colors hover:bg-[#5a6fa8] disabled:opacity-50 disabled:cursor-not-allowed",
                disabled: loading() || email().is_empty() || password().is_empty(),
                onclick: move |_| handle_login(),
                if loading() {
                    "Signing in..."
                } else {
                    "Sign In"
                }
            }
        }
    }
}