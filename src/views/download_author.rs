use crate::components::{DesktopAppDownloadPanel, SectionPanel};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn DownloadAuthor() -> Element {
    rsx! {
        SectionPanel {
            DesktopAppDownloadPanel {
                app_name: "Proteus Author".to_string(),
                summary: "Author and package .prot projects with the desktop editor.".to_string(),
                manifest_url: "https://github.com/Proteus-Audio/proteus-author/releases/latest/download/downloads.json".to_string(),
                github_latest_api_url: "https://api.github.com/repos/Proteus-Audio/proteus-author/releases/latest".to_string(),
                fallback_release_url: "https://github.com/Proteus-Audio/proteus-author/releases/latest".to_string(),
                repo_url: "https://github.com/Proteus-Audio/proteus-author".to_string(),
            }
            p {
                class: "mt-4 text-sm text-muted",
                "New to Proteus Author? "
                Link {
                    to: Route::AppAuthor {},
                    class: "underline decoration-[var(--primary)] decoration-1 underline-offset-2 hover:text-[var(--primary-deep)]",
                    "See its features and screenshots"
                }
                "."
            }
        }
    }
}
