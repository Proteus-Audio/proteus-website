use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn SectionPanel(children: Element) -> Element {
    rsx! {
        section {
            class: "surface-card p-5 md:p-6",
            {children}
        }
    }
}

#[component]
pub fn InfoCard(title: String, description: String) -> Element {
    rsx! {
        article {
            class: "surface-card p-4",
            h3 { class: "text-lg font-semibold text-[var(--text)]", "{title}" }
            p { class: "mt-2 text-sm leading-6 text-muted", "{description}" }
        }
    }
}

#[component]
pub fn DownloadCard(name: String, description: String, to: Route, action_label: String) -> Element {
    rsx! {
        article {
            class: "surface-card p-4",
            h3 { class: "text-lg font-semibold text-[var(--text)]", "{name}" }
            p { class: "mt-2 text-sm leading-6 text-muted", "{description}" }
            Link {
                to,
                class: "mt-4 inline-block rounded-sm border border-[var(--line)] bg-white px-4 py-2 text-sm font-semibold text-[var(--text)] transition hover:border-[var(--primary)] hover:text-[var(--primary-deep)]",
                "{action_label}"
            }
        }
    }
}

#[component]
pub fn CtaLink(to: Route, label: String, primary: bool) -> Element {
    let class = if primary {
        "rounded-sm bg-[var(--primary)] px-4 py-2.5 text-sm font-bold text-white transition hover:bg-[var(--primary-deep)]"
    } else {
        "rounded-sm border border-[var(--line)] bg-white px-4 py-2.5 text-sm font-bold text-[var(--text)] transition hover:border-[var(--primary)] hover:text-[var(--primary-deep)]"
    };

    rsx! {
        Link {
            to,
            class,
            "{label}"
        }
    }
}

/// Application screenshot served from `/public/images`.
///
/// `width` and `height` are the intrinsic pixel size, so the browser can
/// reserve space before the image loads.
#[component]
pub fn Screenshot(
    src: String,
    alt: String,
    width: u32,
    height: u32,
    caption: Option<String>,
    #[props(default = true)] lazy: bool,
) -> Element {
    rsx! {
        figure {
            img {
                class: "block h-auto w-full rounded-sm border border-[var(--line)]",
                src,
                alt,
                width: "{width}",
                height: "{height}",
                loading: if lazy { "lazy" } else { "eager" },
            }
            if let Some(caption) = caption {
                figcaption { class: "mt-2 text-sm leading-6 text-muted", "{caption}" }
            }
        }
    }
}

/// Silent, looping feature demo served from `/public/video`.
#[component]
pub fn FeatureVideo(src: String, poster: String, label: String) -> Element {
    rsx! {
        video {
            class: "w-full rounded-sm border border-[var(--line)] bg-black object-cover",
            src,
            poster,
            aria_label: label,
            autoplay: true,
            muted: true,
            r#loop: true,
            playsinline: true,
            preload: "metadata",
        }
    }
}

/// Two-column list of actions and the keys that trigger them.
#[component]
pub fn ShortcutTable(shortcuts: Vec<(&'static str, &'static str)>) -> Element {
    rsx! {
        table { class: "w-full text-left text-sm",
            thead { class: "sr-only",
                tr {
                    th { scope: "col", "Action" }
                    th { scope: "col", "Keys" }
                }
            }
            tbody {
                for (action, keys) in shortcuts {
                    tr { key: "{action}", class: "border-b border-[var(--line)] last:border-b-0",
                        td { class: "py-2 pr-4 text-muted", "{action}" }
                        td { class: "py-2 text-right font-semibold text-[var(--text)]", "{keys}" }
                    }
                }
            }
        }
    }
}
