use crate::components::{CtaLink, InfoCard, Screenshot, SectionPanel};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Landing() -> Element {
    rsx! {
        section {
            class: "surface-card grid gap-4 p-5 md:grid-cols-[1.3fr_0.7fr] md:p-6",
            div {
                class: "space-y-4",
                p {
                    class: "font-silkscreen text-[11px] tracking-[0.06em] text-[var(--primary-deep)]",
                    "Procedural Variable Playback"
                }
                h2 {
                    class: "text-3xl font-extrabold leading-tight text-[var(--text)] md:text-5xl",
                    "An experimental audio format for recorded music."
                }
                p {
                    class: "max-w-3xl text-sm leading-7 text-muted md:text-base",
                    "Proteus Audio explores non-fixed audio playback by bundling a track into a container with internally grouped alternatives. Randomizing these internal audio alternates allows something of a unique performance every time you press play."
                }
                div { class: "flex flex-wrap gap-2.5",
                    CtaLink {
                        to: Route::Downloads {},
                        label: "Go to Downloads".to_string(),
                        primary: true,
                    }
                    CtaLink {
                        to: Route::About {},
                        label: "Read About the Idea".to_string(),
                        primary: false,
                    }
                }
            }

            div {
                class: "surface-card flex flex-col items-center justify-center bg-[#f8fbfd] p-4 text-center",
                img {
                    class: "pixelated-icon w-[72%] max-w-[220px]",
                    src: asset!("/assets/images/icon.png"),
                    alt: "Proteus wave icon",
                }
                p { class: "mt-3 text-sm text-muted", "Proteus, the Old Man of the Sea, was the Greek god of change and transformation." }
            }
        }

        section {
            class: "grid gap-4 md:grid-cols-3",
            InfoCard {
                title: "Variable Playback".to_string(),
                description: "One .prot file can produce large numbers of valid combinations from real performances instead of static renders.".to_string(),
            }
            InfoCard {
                title: "Artist-Controlled Structure".to_string(),
                description: "Musicians define tracks, parts, and behavior to maintain an artistic vision determined by humans rather than machines.".to_string(),
            }
            InfoCard {
                title: "Rust + Desktop Tooling".to_string(),
                description: "The authoring workflow is built with modern Rust-driven tooling for performance and maintainability.".to_string(),
            }
        }

        SectionPanel {
            h2 { class: "text-2xl font-bold text-[var(--text)]", "The Applications" }
            p {
                class: "mt-3 max-w-3xl text-sm leading-7 text-muted md:text-base",
                "Build a variable recording in Proteus Author, then play it back in Proteus Player. Both run on macOS, Windows, and Linux."
            }
            div { class: "mt-5 grid items-start gap-6 md:grid-cols-2",
                article { class: "space-y-3",
                    Screenshot {
                        src: "/images/apps/author-overview.webp",
                        alt: "Proteus Author with named tracks, waveforms, level meters, and an effects chain",
                        width: 2480,
                        height: 1880,
                    }
                    h3 { class: "text-lg font-semibold text-[var(--text)]", "Proteus Author" }
                    p { class: "text-sm leading-6 text-muted", "Group alternate takes into tracks, choose where they reshuffle, mix them, and export a single .prot file." }
                    CtaLink { to: Route::AppAuthor {}, label: "Explore Author".to_string(), primary: false }
                }
                article { class: "space-y-3",
                    Screenshot {
                        src: "/images/apps/player-playing.webp",
                        alt: "Proteus Player playing a file, with timeline, reset, pause, shuffle, and volume controls",
                        width: 700,
                        height: 272,
                    }
                    h3 { class: "text-lg font-semibold text-[var(--text)]", "Proteus Player" }
                    p { class: "text-sm leading-6 text-muted", "A small, focused window for each file. Press shuffle to draw a new combination of takes." }
                    CtaLink { to: Route::AppPlayer {}, label: "Explore Player".to_string(), primary: false }
                }
            }
        }
    }
}
