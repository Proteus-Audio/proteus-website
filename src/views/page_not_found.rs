use crate::components::{CtaLink, SectionPanel};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn PageNotFound(segments: Vec<String>) -> Element {
    #[cfg(feature = "server")]
    dioxus::fullstack::FullstackContext::commit_http_status(
        dioxus::fullstack::StatusCode::NOT_FOUND,
        None,
    );

    rsx! {
        SectionPanel {
            div { class: "px-3 py-4 text-center md:p-6",
                p { class: "font-silkscreen text-lg text-[var(--primary-deep)]", "404" }
                h2 { class: "mt-2 text-3xl font-bold text-[var(--text)]", "Page not found" }
                p { class: "mt-3 text-sm leading-7 text-muted md:text-base",
                    "The page you’re looking for may have moved or been removed."
                }
                div { class: "mt-5 flex justify-center",
                    CtaLink { to: Route::Landing {}, label: "Back to home", primary: true }
                }
            }
        }
    }
}
