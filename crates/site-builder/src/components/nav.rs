use maud::{html, Markup};

const PRIMARY_LINKS: &[(&str, &str, bool)] = &[
    ("/", "Home", true),
    ("/path", "Career", true),
    ("/works", "Works", false),
    ("/evidence", "Evidence", true),
];

const MORE_LINKS: &[(&str, &str, &str, bool)] = &[
    ("/software", "Orchestration", "70-week build log & metrics", true),
    ("/atlas", "Atlas", "Accountable personal AI", true),
    ("/aegis", "AEGIS", "On-prem defensive perimeter", true),
    ("/aien", "AIEN", "Local Grace Blackwell runtime", true),
    ("/research", "Research", "LLM inference architecture", true),
    ("/scholar", "Scholar", "WKU thesis, PubMed & Omega", false),
    ("/wku", "WKU · On the Hill", "Climbing the Hill, Bell Tower & chemistry", true),
    ("/symphony", "Symphony", "Multi-model orchestration", false),
    ("/what-i-learned", "What I Learned", "Production ground truth", true),
    ("/dad", "Dad Memorial", "Russell Ballentine", true),
];

const OTHER_WEBSITES: &[(&str, &str, &str)] = &[
    ("https://www.aienos.com/", "aienos.com", "AienOS, Pure Omega & Sovereign AI"),
    ("https://interplane.io/", "interplane.io", "Interplane Forge & Online Omega Compiler"),
    ("https://hopbot.org/", "hopbot.org", "HopBot local-first autonomous droids"),
];

fn route_matches(current_route: &str, path: &str, exact: bool) -> bool {
    if exact {
        current_route == path
    } else {
        current_route == path || current_route.starts_with(&format!("{}/", path))
    }
}

pub fn render_nav(current_route: &str) -> Markup {
    let more_active = MORE_LINKS
        .iter()
        .any(|(path, _, _, exact)| route_matches(current_route, path, *exact));

    html! {
        header class="site-nav" {
            div class="site-nav-inner" {
                a href="/" class="brand" {
                    span class="brand-name" { "Drake Stapleton" }
                    span class="brand-line" { "Engineer & Freedom Fighter" }
                }
                nav class="links" aria-label="Primary" {
                    @for (path, label, exact) in PRIMARY_LINKS {
                        @let is_active = route_matches(current_route, path, *exact);
                        a
                            href=(path)
                            class=(if is_active { "active" } else { "" })
                            aria-current=[if is_active { Some("page") } else { None }]
                        {
                            (label)
                        }
                    }
                    details class=(if more_active { "nav-more is-active" } else { "nav-more" }) {
                        summary class="nav-more-trigger" aria-label="More pages" {
                            span { "More" }
                            span class="nav-more-caret" aria-hidden="true" { "▾" }
                        }
                        div class="nav-more-menu" role="menu" aria-label="Additional pages" {
                            @for (path, label, desc, exact) in MORE_LINKS {
                                @let is_active = route_matches(current_route, path, *exact);
                                a
                                    href=(path)
                                    role="menuitem"
                                    class=(if is_active { "nav-more-item active" } else { "nav-more-item" })
                                    aria-current=[if is_active { Some("page") } else { None }]
                                {
                                    span class="nav-more-title" { (label) }
                                    span class="nav-more-desc" { (desc) }
                                }
                            }
                            div class="nav-more-divider" role="separator" {}
                            p class="nav-more-section-label" { "Other Websites" }
                            @for (url, label, desc) in OTHER_WEBSITES {
                                a
                                    href=(url)
                                    role="menuitem"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="nav-more-item is-external"
                                {
                                    span class="nav-more-title" { (label) " ->" }
                                    span class="nav-more-desc" { (desc) }
                                }
                            }
                        }
                    }
                    a
                        href="https://x.com/drakestapleton"
                        class="nav-x-badge"
                        target="_blank"
                        rel="me noopener noreferrer"
                        aria-label="Contact me on X (@drakestapleton)"
                        title="Contact me on X (@drakestapleton)"
                    {
                        svg class="nav-x-mark" width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" focusable="false" {
                            path d="M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z" {}
                        }
                    }
                }
            }
        }
    }
}
