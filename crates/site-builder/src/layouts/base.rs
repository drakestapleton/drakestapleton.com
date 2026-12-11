use maud::{html, Markup, DOCTYPE};

pub struct PageMeta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub canonical_url: &'a str,
    pub current_route: &'a str,
}

pub fn render_base_layout(meta: &PageMeta, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (meta.title) }
                meta name="description" content=(meta.description);
                link rel="canonical" href=(meta.canonical_url);
                link rel="icon" type="image/svg+xml" href="/favicon.svg";

                // Open Graph / Twitter Meta
                meta property="og:title" content=(meta.title);
                meta property="og:description" content=(meta.description);
                meta property="og:url" content=(meta.canonical_url);
                meta property="og:type" content="website";
                meta property="og:image" content="https://www.drakestapleton.com/og.png";
                meta name="twitter:card" content="summary_large_image";
                meta name="twitter:title" content=(meta.title);
                meta name="twitter:description" content=(meta.description);
                meta name="twitter:image" content="https://www.drakestapleton.com/og.png";

                // First-Party Stylesheets (zero third-party fonts or CDNs)
                link rel="stylesheet" href="/assets/style.css";
                link rel="stylesheet" href="/assets/reader.css";
                link rel="stylesheet" href="/assets/engine.css";
                link rel="stylesheet" href="/assets/interest.css";

                // Zero-dependency showcase and silicon instrument stage interactivity
                script defer src="/js/showcase.js" {}
                script defer src="/js/flywheel-zoom.js" {}
            }
            body {
                div id="root" {
                    div class="site-shell" {
                        a href="#main-content" class="skip-link" { "Skip to main content" }
                        (crate::components::nav::render_nav(meta.current_route))
                        main id="main-content" {
                            (content)
                        }
                        (crate::components::footer::render_footer())
                    }
                }
            }
        }
    }
}
