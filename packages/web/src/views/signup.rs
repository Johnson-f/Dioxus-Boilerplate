use dioxus::prelude::*;
use ui::SignupForm;

#[component]
pub fn Signup() -> Element {
    rsx! {
        div {
            class: "min-h-screen flex items-center justify-center",
            SignupForm {}
        }
    }
}

