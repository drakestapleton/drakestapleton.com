use maud::{html, Markup};

const PRIMARY_LINKS: &[(&str, &str, bool)] = &[
    ("/", "Home", true),
    ("/path/", "Career", true),
    ("/works/", "Works", false),
    ("/evidence/", "Evidence", true),
];

const MORE_LINKS: &[(&str, &str, &str, bool)] = &[
    ("/software/", "Orchestration", "70-week build log & metrics", true),
    ("/atlas/", "Atlas", "Accountable personal AI", true),
    ("/aegis/", "AEGIS", "On-prem defensive perimeter", true),
    ("/aien/", "AIEN", "Local Grace Blackwell runtime", true),
    ("/research/", "Research", "LLM inference architecture", true),
    ("/scholar/", "Scholar", "WKU thesis, PubMed & Omega", false),
    ("/wku/", "WKU · On the Hill", "Climbing the Hill, Bell Tower & chemistry", true),
    ("/symphony/", "Symphony", "Multi-model orchestration", false),
    ("/what-i-learned/", "What I Learned", "Production ground truth", true),
    ("/dad/", "Dad Memorial", "Russell Ballentine", true),
];

const OTHER_WEBSITES: &[(&str, &str, &str)] = &[
    ("https://www.aienos.com/", "aienos.com", "AienOS, Pure Omega & Sovereign AI"),
    ("https://interplane.io/", "interplane.io", "Interplane Forge & Online Omega Compiler"),
    ("https://hopbot.org/", "hopbot.org", "HopBot local-first autonomous droids"),
];

fn route_matches(current_route: &str, path: &str, exact: bool) -> bool {
    let cur = if current_route == "/" {
        "/"
    } else {
        current_route.trim_end_matches('/')
    };
    let target = if path == "/" {
        "/"
    } else {
        path.trim_end_matches('/')
    };
    if exact {
        cur == target
    } else {
        cur == target || cur.starts_with(&format!("{}/", target))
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
                    div class="nav-external-group" aria-label="External profiles and sites" {
                        a
                            href="https://www.aienos.com/"
                            class="nav-ext-pill"
                            target="_blank"
                            rel="me noopener noreferrer"
                            aria-label="AienOS (aienos.com)"
                            title="AienOS (aienos.com)"
                        {
                            "AienOS"
                        }
                        a
                            href="https://interplane.io/"
                            class="nav-ext-pill"
                            target="_blank"
                            rel="me noopener noreferrer"
                            aria-label="Interplane (interplane.io)"
                            title="Interplane (interplane.io)"
                        {
                            "Interplane"
                        }
                        a
                            href="https://github.com/drakestapleton"
                            class="nav-ext-pill nav-ext-pill-icon"
                            target="_blank"
                            rel="me noopener noreferrer"
                            aria-label="GitHub (@drakestapleton)"
                            title="GitHub (@drakestapleton)"
                        {
                            svg class="nav-x-mark" width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" focusable="false" {
                                path d="M12 .5C5.649.5.5 5.649.5 12c0 5.084 3.292 9.395 7.86 10.916.575.106.785-.25.785-.555 0-.274-.01-1.001-.015-1.964-3.197.694-3.872-1.54-3.872-1.54-.523-1.328-1.277-1.682-1.277-1.682-1.044-.714.079-.699.079-.699 1.154.081 1.761 1.185 1.761 1.185 1.026 1.758 2.692 1.25 3.348.956.104-.743.401-1.25.73-1.538-2.552-.29-5.236-1.276-5.236-5.68 0-1.255.448-2.281 1.184-3.085-.119-.291-.513-1.46.112-3.044 0 0 .966-.309 3.163 1.179A11.01 11.01 0 0 1 12 6.065c.977.005 1.961.132 2.88.387 2.195-1.488 3.159-1.179 3.159-1.179.627 1.584.233 2.753.114 3.044.737.804 1.182 1.83 1.182 3.085 0 4.415-2.688 5.387-5.249 5.672.413.356.78 1.057.78 2.131 0 1.539-.014 2.78-.014 3.158 0 .308.207.667.791.554C20.213 21.391 23.5 17.082 23.5 12 23.5 5.649 18.351.5 12 .5Z" {}
                            }
                            span { "GitHub" }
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
}
