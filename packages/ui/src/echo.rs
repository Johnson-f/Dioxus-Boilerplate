use dioxus::prelude::*;

/// Echo component that demonstrates fullstack server functions.
#[component]
pub fn Echo() -> Element {
    let mut response = use_signal(|| String::new());

    rsx! {
        div {
            class: "w-[360px] mx-auto mt-12 bg-[#1e222d] p-5 rounded-[10px]",
            h4 {
                class: "m-0 mb-4",
                "ServerFn Echo"
            }
            input {
                class: "border-0 border-b border-white bg-transparent text-white transition-colors outline-none block pb-1.5 w-full focus:border-[#6d85c6]",
                placeholder: "Type here to echo...",
                oninput:  move |event| async move {
                    let data = api::echo(event.value()).await.unwrap();
                    response.set(data);
                },
            }

            if !response().is_empty() {
                p {
                    class: "mt-5 ml-auto",
                    "Server echoed: "
                    i { "{response}" }
                }
            }
        }
    }
}
