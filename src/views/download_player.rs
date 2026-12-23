use crate::components::{DesktopAppDownloadPanel, SectionPanel};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn DownloadPlayer() -> Element {
    rsx! {
        SectionPanel {
            DesktopAppDownloadPanel {
                app_name: "Proteus Player".to_string(),
                summary: "Play individual .prot files in a focused desktop listening application.".to_string(),
                manifest_url: "https://github.com/Proteus-Audio/proteus-player/releases/latest/download/downloads.json".to_string(),
                github_latest_api_url: "https://api.github.com/repos/Proteus-Audio/proteus-player/releases/latest".to_string(),
                fallback_release_url: "https://github.com/Proteus-Audio/proteus-player/releases/latest".to_string(),
                repo_url: "https://github.com/Proteus-Audio/proteus-player".to_string(),
            }
            p {
                class: "mt-4 text-sm text-muted",
                "New to Proteus Player? "
                Link {
                    to: Route::AppPlayer {},
                    class: "underline decoration-[var(--primary)] decoration-1 underline-offset-2 hover:text-[var(--primary-deep)]",
                    "See its features and screenshots"
                }
                "."
            }
        }
    }
}
