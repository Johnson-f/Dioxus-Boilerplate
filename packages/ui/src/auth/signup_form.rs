use dioxus::prelude::*;
use crate::auth::context::use_auth;
use crate::auth::types::AuthError;

/// Signup form component
#[component]
pub fn SignupForm() -> Element {
    let auth = use_auth();
    let mut email = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut confirm_password = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut success = use_signal(|| false);

    rsx! {
        div {
            class: "w-[360px] mx-auto mt-12 bg-[#1e222d] p-5 rounded-[10px]",
            h4 {
                class: "m-0 mb-4 text-white",
                "Sign Up"
            }
            
            if success() {
                div {
                    class: "mb-4 p-3 bg-green-900/30 border border-green-500 rounded text-green-200 text-sm",
                    "Account created successfully! Please check your email to confirm your account."
                }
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
                disabled: (auth.loading)() || success(),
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
                disabled: (auth.loading)() || success(),
            }

            input {
                class: "border-0 border-b border-white bg-transparent text-white transition-colors outline-none block pb-1.5 w-full mb-4 focus:border-[#6d85c6]",
                r#type: "password",
                placeholder: "Confirm Password",
                value: "{confirm_password}",
                oninput: move |e| {
                    confirm_password.set(e.value());
                    error.set(None);
                },
                onkeydown: move |e| {
                    if e.key() == Key::Enter && !(auth.loading)() && !success() {
                        // Clone values BEFORE spawning to avoid borrow conflicts
                        let email_val = email();
                        let password_val = password();
                        let confirm_password_val = confirm_password();
                        
                        if password_val != confirm_password_val {
                            error.set(Some("Passwords do not match".to_string()));
                            return;
                        }
                        
                        spawn(async move {
                            error.set(None);
                            let result = auth.signup(email_val, password_val).await;
                            
                            match result {
                                Ok(_) => {
                                    success.set(true);
                                    email.set(String::new());
                                    password.set(String::new());
                                    confirm_password.set(String::new());
                                }
                                Err(AuthError::EmailNotConfirmed) => {
                                    success.set(true);
                                    email.set(String::new());
                                    password.set(String::new());
                                    confirm_password.set(String::new());
                                }
                                Err(e) => {
                                    error.set(Some(e.to_string()));
                                }
                            }
                        });
                    }
                },
                disabled: (auth.loading)() || success(),
            }

            button {
                class: "w-full bg-[#6d85c6] text-white py-2 px-4 rounded transition-colors hover:bg-[#5a6fa8] disabled:opacity-50 disabled:cursor-not-allowed",
                disabled: (auth.loading)() || success() || email().is_empty() || password().is_empty() || confirm_password().is_empty(),
                onclick: move |_| {
                    // Clone values BEFORE spawning to avoid borrow conflicts
                    let email_val = email();
                    let password_val = password();
                    let confirm_password_val = confirm_password();
                    
                    if password_val != confirm_password_val {
                        error.set(Some("Passwords do not match".to_string()));
                        return;
                    }
                    
                    spawn(async move {
                        error.set(None);
                        let result = auth.signup(email_val, password_val).await;
                        
                        match result {
                            Ok(_) => {
                                success.set(true);
                                email.set(String::new());
                                password.set(String::new());
                                confirm_password.set(String::new());
                            }
                            Err(AuthError::EmailNotConfirmed) => {
                                success.set(true);
                                email.set(String::new());
                                password.set(String::new());
                                confirm_password.set(String::new());
                            }
                            Err(e) => {
                                error.set(Some(e.to_string()));
                            }
                        }
                    });
                },
                if (auth.loading)() {
                    "Creating account..."
                } else if success() {
                    "Account Created!"
                } else {
                    "Sign Up"
                }
            }
        }
    }
}