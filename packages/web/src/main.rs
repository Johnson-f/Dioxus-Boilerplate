use dioxus::prelude::*;

use ui::{Navbar, TAILWIND_CSS};
use views::{Blog, Home};

mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(WebNavbar)]
    #[route("/")]
    Home {},
    #[route("/blog/:id")]
    Blog { id: i32 },
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // Build cool things ✌️

    rsx! {
        // Global app resources
        document::Link { rel: "icon", href: FAVICON }
        // document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        Router::<Route> {}
    }
}

/// A web-specific Router around the shared `Navbar` component
/// which allows us to use the web-specific `Route` enum.
#[component]
fn WebNavbar() -> Element {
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
        }

        Outlet::<Route> {}
    }
}
