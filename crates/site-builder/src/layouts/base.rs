use maud::{html, Markup, PreEscaped, DOCTYPE};
use serde_json::json;

pub struct PageMeta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub canonical_url: &'a str,
    pub current_route: &'a str,
}

const SITE_URL: &str = "https://www.drakestapleton.com/";
const PERSON_ID: &str = "https://www.drakestapleton.com/#person";
const WEBSITE_ID: &str = "https://www.drakestapleton.com/#website";

fn page_schema_type(route: &str) -> &'static str {
    match route {
        "/works" | "/scholar" | "/evidence" | "/software" | "/symphony" => "CollectionPage",
        "/path" | "/wku" | "/what-i-learned" => "ProfilePage",
        _ => "WebPage",
    }
}

pub fn build_json_ld(meta: &PageMeta) -> String {
    let payload = if meta.current_route == "/" {
        json!({
            "@context": "https://schema.org",
            "@graph": [
                {
                    "@type": "Person",
                    "@id": PERSON_ID,
                    "name": "Michael Drake Ballentine (Stapleton)",
                    "alternateName": [
                        "M. Drake Stapleton",
                        "Drake Stapleton",
                        "Michael Drake Ballentine",
                        "Michael Drake Stapleton"
                    ],
                    "url": SITE_URL,
                    "image": "https://www.drakestapleton.com/og.png",
                    "jobTitle": "3M Product Engineer and Independent Systems Researcher",
                    "description": "3M Product Engineer and independent researcher building the Omega programming language, AienOS, Sovereign Intelligence, zero-CUDA Blackwell GB10 GPU systems, Lean 4 formal proofs, Interplane Forge, Hop for Mac, Yang-Mills lattice gauge theory, and accelerated cure oncology preprints.",
                    "alumniOf": {
                        "@type": "CollegeOrUniversity",
                        "name": "Western Kentucky University",
                        "url": "https://www.wku.edu/"
                    },
                    "sameAs": [
                        "https://www.aienos.com/",
                        "https://interplane.io/",
                        "https://hopbot.org/",
                        "https://github.com/drakestapleton",
                        "https://x.com/drakestapleton"
                    ],
                    "knowsAbout": [
                        "Omega programming language",
                        "AienOS",
                        "Sovereign Intelligence",
                        "Zero-CUDA Blackwell GB10 GPU computing",
                        "Lean 4 formal verification",
                        "Yang-Mills lattice gauge theory",
                        "Interplane Forge",
                        "Hop for Mac",
                        "Accelerated cure oncology preprints",
                        "Nanomaterials chemistry"
                    ]
                },
                {
                    "@type": "WebSite",
                    "@id": WEBSITE_ID,
                    "url": SITE_URL,
                    "name": "Michael Drake Ballentine (Stapleton)",
                    "alternateName": "Drake Stapleton",
                    "description": "Personal record and engineering archive of Michael Drake Ballentine (Stapleton): Omega programming language, AienOS, Sovereign Intelligence, zero-CUDA Blackwell GB10 GPU computing, and Lean 4 formal verification.",
                    "inLanguage": "en-US",
                    "publisher": { "@id": PERSON_ID },
                    "about": { "@id": PERSON_ID }
                },
                {
                    "@type": "ProfilePage",
                    "@id": "https://www.drakestapleton.com/#webpage",
                    "url": meta.canonical_url,
                    "name": meta.title,
                    "description": meta.description,
                    "inLanguage": "en-US",
                    "isPartOf": { "@id": WEBSITE_ID },
                    "mainEntity": { "@id": PERSON_ID }
                }
            ]
        })
    } else {
        let schema_type = page_schema_type(meta.current_route);
        let webpage_id = format!("{}#webpage", meta.canonical_url);
        let mut page_obj = json!({
            "@context": "https://schema.org",
            "@type": schema_type,
            "@id": webpage_id,
            "url": meta.canonical_url,
            "name": meta.title,
            "description": meta.description,
            "inLanguage": "en-US",
            "isPartOf": {
                "@type": "WebSite",
                "@id": WEBSITE_ID,
                "name": "Michael Drake Ballentine (Stapleton)",
                "url": SITE_URL
            },
            "author": {
                "@type": "Person",
                "@id": PERSON_ID,
                "name": "Michael Drake Ballentine (Stapleton)",
                "alternateName": [
                    "M. Drake Stapleton",
                    "Drake Stapleton"
                ],
                "url": SITE_URL
            },
            "about": {
                "@id": PERSON_ID
            }
        });
        if schema_type == "ProfilePage" {
            if let Some(map) = page_obj.as_object_mut() {
                map.insert("mainEntity".to_string(), json!({ "@id": PERSON_ID }));
            }
        }
        page_obj
    };

    serde_json::to_string(&payload)
        .expect("Failed to serialize JSON-LD")
        .replace("</", "<\\/")
}

pub fn render_base_layout(meta: &PageMeta, content: Markup) -> Markup {
    let json_ld = build_json_ld(meta);

    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (meta.title) }
                meta name="description" content=(meta.description);
                @if meta.current_route == "/404" {
                    meta name="robots" content="noindex, follow";
                }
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

                // Schema.org JSON-LD
                script type="application/ld+json" { (PreEscaped(&json_ld)) }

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn home_json_ld_contains_person_website_and_same_as() {
        let meta = PageMeta {
            title: "Michael Drake Ballentine (Stapleton) | Omega, AienOS & Lean 4",
            description: "My engineering record.",
            canonical_url: "https://www.drakestapleton.com/",
            current_route: "/",
        };
        let raw = build_json_ld(&meta);
        let parsed: Value = serde_json::from_str(&raw).expect("home JSON-LD must parse");
        let graph = parsed["@graph"].as_array().expect("home JSON-LD must have @graph");
        let person = graph
            .iter()
            .find(|node| node["@type"] == "Person")
            .expect("missing Person node");
        assert_eq!(person["name"], "Michael Drake Ballentine (Stapleton)");
        assert_eq!(person["url"], "https://www.drakestapleton.com/");
        let same_as: Vec<&str> = person["sameAs"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        for expected in [
            "https://www.aienos.com/",
            "https://interplane.io/",
            "https://hopbot.org/",
            "https://github.com/drakestapleton",
            "https://x.com/drakestapleton",
        ] {
            assert!(same_as.contains(&expected), "missing sameAs {expected}");
        }
        assert!(
            graph.iter().any(|node| node["@type"] == "WebSite"),
            "missing WebSite node"
        );
    }

    #[test]
    fn subpage_json_ld_uses_collection_profile_and_webpage_types() {
        let works_meta = PageMeta {
            title: "Works & Shipped Systems | M. Drake Stapleton",
            description: "My public catalog.",
            canonical_url: "https://www.drakestapleton.com/works/",
            current_route: "/works",
        };
        let works_val: Value = serde_json::from_str(&build_json_ld(&works_meta)).unwrap();
        assert_eq!(works_val["@type"], "CollectionPage");
        assert_eq!(works_val["url"], "https://www.drakestapleton.com/works/");
        assert_eq!(works_val["author"]["@id"], PERSON_ID);

        let path_meta = PageMeta {
            title: "Career Path",
            description: "My career path.",
            canonical_url: "https://www.drakestapleton.com/path/",
            current_route: "/path",
        };
        let path_val: Value = serde_json::from_str(&build_json_ld(&path_meta)).unwrap();
        assert_eq!(path_val["@type"], "ProfilePage");
        assert_eq!(path_val["mainEntity"]["@id"], PERSON_ID);

        let work_item_meta = PageMeta {
            title: "AIEN | Works by Drake Stapleton",
            description: "AIEN dossier.",
            canonical_url: "https://www.drakestapleton.com/works/aien/",
            current_route: "/works/aien",
        };
        let item_val: Value = serde_json::from_str(&build_json_ld(&work_item_meta)).unwrap();
        assert_eq!(item_val["@type"], "WebPage");
        assert_eq!(item_val["url"], "https://www.drakestapleton.com/works/aien/");
        assert_eq!(item_val["author"]["@id"], PERSON_ID);
    }
}
