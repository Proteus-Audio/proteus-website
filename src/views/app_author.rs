use crate::components::{CtaLink, FeatureVideo, InfoCard, Screenshot, SectionPanel, ShortcutTable};
use crate::Route;
use dioxus::prelude::*;

const SHORTCUTS: &[(&str, &str)] = &[
    ("Play / pause", "Space"),
    ("Shuffle takes", "S"),
    ("Return to start", "Enter"),
    ("Zoom timeline", "Cmd/Ctrl + = / -"),
    ("Zoom waveform height", "Cmd/Ctrl + Shift + = / -"),
    ("Scroll timeline", "Alt + Left / Right"),
    ("Follow mode", "Alt + F"),
    ("Shuffle point tool", "Alt + P"),
    ("Export .prot file", "Cmd/Ctrl + Shift + E"),
];

#[component]
pub fn AppAuthor() -> Element {
    let row_class = "grid items-center gap-6 lg:grid-cols-2";
    let heading_class = "text-2xl font-bold text-[var(--text)]";
    let body_class = "mt-3 text-sm leading-7 text-muted md:text-base";

    rsx! {
        SectionPanel {
            h2 { class: "text-3xl font-bold text-[var(--text)]", "Proteus Author" }
            p {
                class: "mt-3 max-w-3xl text-sm leading-7 text-muted md:text-base",
                "Proteus Author is a DAW-inspired desktop editor for building variable recordings. Give each part several takes, decide where they can change, set the mix, and export everything as one .prot file."
            }
            div { class: "mt-4 flex flex-wrap gap-2.5",
                CtaLink { to: Route::DownloadAuthor {}, label: "Download Proteus Author".to_string(), primary: true }
                CtaLink { to: Route::Downloads {}, label: "Get the Demo Project".to_string(), primary: false }
            }
            div { class: "mt-6",
                Screenshot {
                    src: "/images/apps/author-overview.webp",
                    alt: "The Proteus Author window: transport controls, three tracks with waveforms, level meters, master gain, and four effects in the rack",
                    width: 2480,
                    height: 1880,
                    caption: "The demo project playing in Proteus Author 0.11 on Linux.",
                    lazy: false,
                }
            }
        }

        SectionPanel {
            div { class: row_class,
                div {
                    h3 { class: heading_class, "Many takes, one track" }
                    p { class: body_class,
                        "Drop WAV or MP3 files onto a track to make them alternatives for the same part. Proteus picks one of them each time the project is shuffled."
                    }
                    p { class: body_class,
                        "Open a track’s folder to see or remove its takes. If audio files move on disk, Author asks you to locate one and looks for the other missing files from there."
                    }
                }
                Screenshot {
                    src: "/images/apps/author-takes.webp",
                    alt: "Track contents panel listing three alternate clarinet takes",
                    width: 860,
                    height: 500,
                }
            }
        }

        SectionPanel {
            div { class: row_class,
                div {
                    h3 { class: heading_class, "Shuffle points" }
                    p { class: body_class,
                        "A shuffle point is a moment where a track picks a new random take mid-piece. Use one to choose a different vocal take for each verse, or a different rhythm part for each phrase."
                    }
                    p { class: body_class,
                        "Turn on the shuffle point tool, then click a waveform to add a point or click an existing point to remove it."
                    }
                }
                FeatureVideo {
                    src: "/video/shuffle-point-silent.mov",
                    poster: "/video/shuffle-point-poster.webp",
                    label: "Adding a shuffle point to a track",
                }
            }
            div { class: "mt-6",
                Screenshot {
                    src: "/images/apps/author-shuffle-points.webp",
                    alt: "Three rhythm tracks with red shuffle point markers, each section labelled with the take selected for it",
                    width: 2060,
                    height: 1375,
                    caption: "Red markers show the shuffle points. The label on each section names the take chosen for it. With its six tracks and their shuffle points, the demo project has 150,994,944 possible combinations.",
                }
            }
        }

        SectionPanel {
            div { class: row_class,
                div {
                    h3 { class: heading_class, "Mix each track" }
                    p { class: body_class,
                        "Set the level and pan of each track. The settings are stored in the .prot file and applied on playback."
                    }
                    p { class: body_class,
                        "Soon these controls will let you set a range where each playback can apply a different level or pan selected from within the range."
                    }
                }
                FeatureVideo {
                    src: "/video/levels-silent.mov",
                    poster: "/video/levels-poster.webp",
                    label: "Adjusting track level and pan controls",
                }
            }
            div { class: "{row_class} mt-6",
                div { class: "lg:order-last",
                    h4 { class: "text-lg font-semibold text-[var(--text)]", "Mute and solo" }
                    p { class: body_class,
                        "Mute a track, or solo it to hear it alone while you compare takes. Both settings carry into the exported file, so clear them before a final export."
                    }
                }
                Screenshot {
                    src: "/images/apps/author-mute-solo.webp",
                    alt: "A soloed rhythm track highlighted in amber while the track above it is dimmed",
                    width: 2060,
                    height: 1130,
                }
            }
        }

        SectionPanel {
            div { class: row_class,
                div {
                    h3 { class: heading_class, "Effects after the shuffle" }
                    p { class: body_class,
                        "The effects rack processes the master bus after the takes have been chosen and combined. Use it to catch unexpected clipping, or for creative effects that need to hear the whole mix."
                    }
                    p { class: body_class, "Drag effects to change their order, and click one to edit it." }
                }
                FeatureVideo {
                    src: "/video/effects-silent.mov",
                    poster: "/video/effects-poster.webp",
                    label: "Working with the master effects chain",
                }
            }
            div { class: "mt-6 grid items-start gap-6 lg:grid-cols-[1.4fr_1fr]",
                Screenshot {
                    src: "/images/apps/author-effect-editor.webp",
                    alt: "Diffusion reverb editor with knobs for mix, pre-delay, room, decay, damping, and diffusion",
                    width: 2352,
                    height: 952,
                    caption: "Editing the diffusion reverb.",
                }
                Screenshot {
                    src: "/images/apps/author-effects-menu.webp",
                    alt: "Effects menu listing basic reverb, diffusion reverb, convolution reverb, compressor, limiter, low-pass filter, high-pass filter, distortion, and gain",
                    width: 1240,
                    height: 700,
                    caption: "Nine effects are available. Convolution reverb can load your own impulse response.",
                }
            }
        }

        section { class: "grid items-start gap-4 md:grid-cols-2",
            div { class: "grid gap-4",
                InfoCard {
                    title: "Export to .prot".to_string(),
                    description: "Export packs the takes, shuffle points, mix, and effects into one file, ready for Proteus Player or the CLI.".to_string(),
                }
                InfoCard {
                    title: "Saved projects".to_string(),
                    description: "Projects are saved as .protproject files that link to your original audio, so keep the audio alongside them.".to_string(),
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
