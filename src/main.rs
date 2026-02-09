use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        div {
            style: "font-size: 24px; text-align: center; padding: 50px;",
            "Hello World netram2"
        }
    }
}
