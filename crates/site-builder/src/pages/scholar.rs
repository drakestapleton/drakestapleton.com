use maud::{html, Markup};
use crate::pages::data::OMEGA_CHAPTERS;

struct PublishedWork {
    kind: &'static str,
    title: &'static str,
    venue: &'static str,
    summary: &'static str,
    url: &'static str,
    link_label: &'static str,
}

struct ResearchHub {
    href: &'static str,
    kicker: &'static str,
    title: &'static str,
    summary: &'static str,
    cta: &'static str,
}

const PUBLISHED_WORKS: &[PublishedWork] = &[
    PublishedWork {
        kind: "Master's Thesis · 2018",
        title: "Imidazolium Ionic Liquids as Multifunctional Solvents, Ligands, and Reducing Agents for Noble Metal Deposition onto Well-Defined Heterostructures and the Effect of Synthetic History on Catalytic Performance",
        venue: "Western Kentucky University · Department of Chemistry · Advisor: Dr. Lawrence J. Hill",
        summary: "Investigated [BMIM]Tf2N as a multifunctional solvent, ligand, and reducing agent for platinum deposition onto CdSe@CdS nanorods, both thermally and photochemically. Ionic-liquid synthesis outperformed organic-solvent routes in photocatalytic methylene blue degradation.",
        url: "https://digitalcommons.wku.edu/theses/2101/",
        link_label: "Read Thesis (WKU Digital Commons) →",
    },
    PublishedWork {
        kind: "Peer-Reviewed Paper · 2019",
        title: "Deposition of metal particles onto semiconductor nanorods using an ionic liquid",
        venue: "Beilstein Journal of Nanotechnology · 10:718-724 · DOI 10.3762/bjnano.10.71 · PMID 30931213",
        summary: "Platinum, gold, and silver nanoparticles deposited onto CdSe@CdS nanorods from metal salts in an ionic liquid with no added surfactants or reducing agents. Platinum deposited via ionic liquid outperformed organic-solvent controls in photocatalytic dye degradation.",
        url: "https://pubmed.ncbi.nlm.nih.gov/30931213/",
        link_label: "Read Paper (PubMed PMID 30931213) →",
    },
];

const RESEARCH_HUBS: &[ResearchHub] = &[
    ResearchHub {
        href: "/research",
        kicker: "Systems Research · Native Inference",
        title: "Eliminating Software Orchestration Tax",
        summary: "Native Rust ABI, paged unified memory KV cache, and Grace Blackwell telemetry for low-latency LLM inference.",
        cta: "Read Inference Research →",
    },
    ResearchHub {
        href: "/atlas",
        kicker: "Accountable AI · R&D Program",
        title: "Atlas",
        summary: "A persistent, self-directed digital counterpart separating memory, sealed felt state, private monologue, and human authority boundaries.",
        cta: "Explore Atlas →",
    },
    ResearchHub {
        href: "/aegis",
        kicker: "Defensive Perimeter",
        title: "AEGIS",
        summary: "Hardware-enforced containment and immutable forensic evidence preservation for authorized networks (59 of 62 checks passed).",
        cta: "Inspect AEGIS →",
    },
    ResearchHub {
        href: "/aien",
        kicker: "Sovereign Cognitive Architecture",
        title: "AIEN",
        summary: "Compiled Rust and Mojo runtime, hardware TPM 2.0 key vault, and local Grace Blackwell inference with zero disk secrets.",
        cta: "Discover AIEN →",
    },
];

pub fn render_scholar_page() -> Markup {
    html! {
        div class="wrap portrait-wrap aegis-page scholar-page" {
            header class="page-intro aegis-hero" {
                p class="kicker" { "SCHOLAR · ACADEMIC WORK & OPEN MANUSCRIPTS" }
                h1 { "Theories, thoughts, and published science." }
                div class="portrait-deck" {
                    p {
                        "The peer-reviewed record first: a master's thesis and a semiconductor nanorod paper from Western Kentucky University. Below that, the unpublished Omega Framework manuscript and systems research hubs."
                    }
                }
            }

            section class="aegis-response" aria-labelledby="scholar-published-heading" {
                header class="aegis-section-lead" {
                    p class="portrait-index" { "Published Record" }
                    div {
                        h2 id="scholar-published-heading" { "Peer-reviewed chemistry and nanomaterials." }
                        p {
                            "Conducted under Dr. Lawrence J. Hill at Western Kentucky University and archived under my legal name at the time, Michael Drake Ballentine. Full text is openly archived through WKU Digital Commons and PubMed."
                        }
                    }
                }

                div class="evidence-class-grid" {
                    @for work in PUBLISHED_WORKS {
                        article class="evidence-class" {
                            p class="evidence-status" { (work.kind) }
                            h3 { (work.title) }
                            p style="font-size: 13px; color: var(--muted); margin-bottom: 12px;" { (work.venue) }
                            p { (work.summary) }
                            p style="margin-top: 16px;" {
                                a
                                    href=(work.url)
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    style="color: var(--red); font-weight: 700; text-decoration: underline;"
                                {
                                    (work.link_label)
                                }
                            }
                        }
                    }
                }
            }

            section class="aegis-response" aria-labelledby="scholar-omega-featured-heading" {
                header class="aegis-section-lead" {
                    p class="portrait-index" { "Featured Manuscript" }
                    div {
                        h2 id="scholar-omega-featured-heading" { "The Omega Framework" }
                        p {
                            "An unpublished 12-chapter, 2-part theoretical physics manuscript exploring an observer-dependent algebraic resolution of spacetime singularities in general relativity and quantum gravity."
                        }
                    }
                }

                article class="evidence-class" style="border-top: 4px solid var(--red);" {
                    p class="evidence-status" { "UNPUBLISHED MANUSCRIPT · 12 CHAPTERS · 2 PARTS" }
                    h3 { "The Omega Framework: Observer-Dependent Resolution of Singularities" }
                    p {
                        "Assigns division by zero a finite, observer-dependent quantity (x/0 = Omega * exp(i * tau)) via holonomy of an observer connection, deriving variational field equations, black-hole curvature invariants, and falsifiable LISA/LIGO predictions alongside candid open problems."
                    }
                    div class="hero-actions" style="margin-top: 20px;" {
                        a href="/scholar/omega" class="btn btn-primary" { "Browse All 12 Chapters →" }
                        a href="/evidence" class="btn btn-secondary" { "Inspect Verification Standards" }
                    }
                }
            }

            section class="aegis-response" aria-labelledby="scholar-hubs-heading" {
                header class="aegis-section-lead" {
                    p class="portrait-index" { "Research Hubs" }
                    div {
                        h2 id="scholar-hubs-heading" { "Systems research and sovereign architectures." }
                        p {
                            "Independent engineering research bridging compiled inference kernels, bounded multi-agent orchestration, and defensive telemetry."
                        }
                    }
                }

                div class="evidence-class-grid" {
                    @for hub in RESEARCH_HUBS {
                        article class="evidence-class" {
                            p class="evidence-status" { (hub.kicker) }
                            h3 { (hub.title) }
                            p { (hub.summary) }
                            p style="margin-top: 16px;" {
                                a href=(hub.href) style="color: var(--red); font-weight: 700; text-decoration: underline;" {
                                    (hub.cta)
                                }
                            }
                        }
                    }
                }
            }

            section class="aegis-knockout" aria-labelledby="scholar-honesty-heading" {
                p class="portrait-index" { "Epistemic Discipline" }
                h2 id="scholar-honesty-heading" { "Keep peer-reviewed proof separate from open exploration." }
                p {
                    "Published nanomaterials papers carry peer review and archived laboratory data. Working manuscripts such as The Omega Framework are shared openly so readers can inspect the derivations, check the error budgets, and challenge open gaps without inflated claims."
                }
                div class="aegis-actions" {
                    span { "WKU Thesis 2101" }
                    span { "PMID 30931213" }
                    span { "12-Chapter Omega Browser" }
                    span { "Zero Unverified Authority" }
                }
            }
        }
    }
}

pub fn render_omega_page() -> Markup {
    let total = OMEGA_CHAPTERS.len();

    html! {
        div class="wrap portrait-wrap aegis-page omega-page" {
            header class="page-intro aegis-hero" {
                p class="kicker" { "SCHOLAR · UNPUBLISHED MANUSCRIPT" }
                h1 { "The Omega Framework: An Observer-Dependent Resolution of Singularities in General Relativity and Quantum Gravity." }
                div class="portrait-deck" {
                    p {
                        "A manuscript in progress. Classical general relativity predicts infinities where collapsing matter and the early universe evolve toward unbounded curvature. This framework assigns division by zero a finite, observer-dependent value, x/0 = Omega * exp(i * tau), and derives testable predictions across 12 chapters."
                    }
                }
            }

            div class="aegis-scope-strip" aria-label="Manuscript highlights" {
                span { "12 Chapters · 2 Parts" }
                span class="unit" { "x/0 = Omega * exp(i * tau)" }
                span { "Finite curvature at r = 0" }
                span { "Status: unpublished manuscript" }
            }

            section class="aegis-response" aria-labelledby="omega-chapters-heading" {
                div style="display: flex; align-items: baseline; justify-content: space-between; flex-wrap: wrap; gap: 16px; margin-bottom: 18px;" {
                    div {
                        p class="portrait-index" style="margin-bottom: 6px;" { "Interactive Chapter Browser" }
                        h2 id="omega-chapters-heading" style="margin: 0;" { "Chapters across Part I & Part II" }
                    }
                }

                div class="claim-filters" role="group" aria-label="Filter chapters by part" {
                    button
                        type="button"
                        class="claim-filter-btn active"
                        data-omega-part="ALL"
                        aria-pressed="true"
                    {
                        "All Chapters (" (total) ")"
                    }
                    button
                        type="button"
                        class="claim-filter-btn"
                        data-omega-part="Part I"
                        aria-pressed="false"
                    {
                        "Part I · Core Theory (5)"
                    }
                    button
                        type="button"
                        class="claim-filter-btn"
                        data-omega-part="Part II"
                        aria-pressed="false"
                    {
                        "Part II · Observational Predictions (7)"
                    }
                }

                div style="display: flex; flex-wrap: wrap; gap: 12px; align-items: center; margin-bottom: 16px;" {
                    label for="omega-search-input" class="visually-hidden" { "Search Omega framework chapters" }
                    input
                        id="omega-search-input"
                        type="search"
                        data-omega-search
                        placeholder="Search chapters (LISA, algebra, holonomy, singularity)..."
                        aria-label="Search Omega framework chapters"
                        style="flex: 1 1 260px; min-height: 44px; padding: 10px 14px; border-radius: 6px; border: 1px solid var(--line-strong); background: var(--paper); color: var(--ink); font-size: 15px;";
                    button
                        type="button"
                        class="btn btn-secondary"
                        data-omega-reset
                        style="min-height: 44px;"
                    {
                        "Reset Filter"
                    }
                }

                p data-omega-count aria-live="polite" style="font-size: 14px; color: var(--muted); margin-bottom: 20px;" {
                    "Showing " (total) " of " (total) " chapters"
                }

                div class="evidence-class-grid" {
                    @for chapter in OMEGA_CHAPTERS {
                        article
                            class="evidence-class"
                            data-omega-card
                            data-part=(chapter.part)
                        {
                            p class="evidence-status" {
                                "Chapter " (chapter.number) " · " (chapter.part_label)
                            }
                            h3 { (chapter.title) }
                            p { (chapter.summary) }
                        }
                    }
                }

                div data-omega-empty hidden class="evidence-notice" style="margin-top: 20px;" {
                    strong { "No chapters match that filter. " }
                    "Try clearing the search query or searching for terms like \"LISA\", \"algebra\", \"holonomy\", or \"singularity\"."
                }
            }

            section class="aegis-knockout" aria-labelledby="omega-status-heading" {
                p class="portrait-index" { "Honest Status" }
                h2 id="omega-status-heading" { "Where this manuscript stands." }
                p {
                    "This is an unpublished manuscript, not a peer-reviewed paper. It has not been submitted to a journal or posted to a preprint server. The manuscript's own analysis reports null statistical significance against current gravitational-wave and cosmological data and explicitly flags open problems: dimensional inconsistencies in select predictions, tension with cosmic microwave background bounds, and an observer connection not yet derived from first principles."
                }
                p style="margin-top: 16px; color: var(--ink-secondary);" {
                    "It is published openly here so readers can inspect the algebraic construction, verify the error analysis, and critique the gaps directly."
                }
                div class="aegis-actions" {
                    a href="/scholar" style="color: var(--accent-cyan); text-decoration: underline; font-weight: 700;" { "<- Back to Scholar Index" }
                    a href="/research" style="color: var(--accent-cyan); text-decoration: underline; font-weight: 700;" { "View Systems Research ->" }
                }
            }
        }
    }
}
