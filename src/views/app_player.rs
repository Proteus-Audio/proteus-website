use crate::components::{CtaLink, InfoCard, Screenshot, SectionPanel, ShortcutTable};
use crate::Route;
use dioxus::prelude::*;

const SHORTCUTS: &[(&str, &str)] = &[
    ("Play / pause", "Space"),
    ("Back / forward 5 seconds", "Left / Right"),
    ("Open file", "Cmd/Ctrl + O"),
    ("New window", "Cmd/Ctrl + N"),
    ("Close window", "Cmd/Ctrl + W"),
    ("Zoom interface", "Cmd/Ctrl + = / -"),
];

#[component]
pub fn AppPlayer() -> Element {
    let body_class = "mt-3 text-sm leading-7 text-muted md:text-base";

    rsx! {
        SectionPanel {
            div { class: "grid items-center gap-6 lg:grid-cols-2",
                div {
                    h2 { class: "text-3xl font-bold text-[var(--text)]", "Proteus Player" }
                    p { class: body_class,
                        "Proteus Player is a small desktop app for listening to .prot files. Inspired by Apple’s QuickTime Player, it gives each file its own window and stays out of the way."
                    }
                    p { class: body_class,
                        "The takes inside a .prot file are combined as it plays, using the shuffle points, mix, and effects set in Proteus Author."
                    }
                    div { class: "mt-4 flex flex-wrap gap-2.5",
                        CtaLink { to: Route::DownloadPlayer {}, label: "Download Proteus Player".to_string(), primary: true }
                        CtaLink { to: Route::Downloads {}, label: "Get Demo Files".to_string(), primary: false }
                    }
                }
                img {
                    class: "mx-auto h-auto w-full max-w-[462px]",
                    src: "/images/prot-player-25-02-2026.webp",
                    alt: "Proteus Player on macOS playing SideToSide.prot",
                }
            }
        }

        SectionPanel {
            div { class: "grid items-center gap-6 lg:grid-cols-2",
                Screenshot {
                    src: "/images/apps/player-playing.webp",
                    alt: "Proteus Player on Linux, six seconds into a file, with reset, pause, and shuffle buttons between the timeline and volume sliders",
                    width: 700,
                    height: 272,
                    caption: "The full-length demo playing in Proteus Player 0.5 on Linux.",
                }
                div {
                    h3 { class: "text-2xl font-bold text-[var(--text)]", "A new version on demand" }
                    p { class: body_class,
                        "Press shuffle to draw a new combination of takes. Reset stops playback, returns to the start, and draws a new combination too."
                    }
                    p { class: body_class,
                        "The rest is what you would expect: a timeline to seek through, play and pause, and volume."
                    }
                }
            }
        }

        section { class: "grid items-start gap-4 md:grid-cols-2",
            div { class: "grid gap-4",
                InfoCard {
                    title: "Supported files".to_string(),
                    description: "Opens .prot and .mka containers, plus ordinary WAV, MP3, OGG, and AIFF audio.".to_string(),
                }
                InfoCard {
                    title: "One window per file".to_string(),
                    description: "Open several files at once, each with its own playback and volume controls.".to_string(),
                }
                InfoCard {
                    title: "Platforms".to_string(),
                    description: "macOS (Apple silicon and Intel), Windows (x64 and ARM64), and Linux (x86-64 and ARM64).".to_string(),
                }
            }
            div { class: "surface-card p-4",
                h3 { class: "mb-2 text-lg font-semibold text-[var(--text)]", "Keyboard shortcuts" }
                ShortcutTable { shortcuts: SHORTCUTS.to_vec() }
            }
        }
    }
}
