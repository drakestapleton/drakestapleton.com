use maud::{html, Markup};
use crate::components::telemetry::render_telemetry_bar;
use crate::components::voicemark::render_his_words;

pub fn render_home_page() -> Markup {
    html! {
        div class="home-page" {
            // Live Telemetry Bar
            (render_telemetry_bar())

            // Hero Section
            section class="hero-section" aria-labelledby="hero-heading" {
                div class="hero-inner" {
                    p class="eyebrow" { "SOVEREIGN COGNITIVE ARCHITECTURE & VERIFIED SYSTEMS" }
                    h1 id="hero-heading" class="hero-title" {
                        "Drake Stapleton"
                    }
                    p class="hero-subtitle" {
                        "Freedom Fighter · AI Architect & Operator · Born 1994 · Tennessee to Springfield, Missouri"
                    }
                    p class="hero-lead" {
                        "Building a Machine-Native Habitat for deterministic AI self-play on bare Grace Blackwell silicon: verifiable-reward proof loops, trustless distributed verification, permissionless open math and optimization scoreboards, and sealed bare-metal silicon appliances. Every claim runs under operator authority with 0 sorry, 0 native_decide, load-bearing negative controls, XID_DELTA=0 live silicon receipts, and explicit OPEN boundaries."
                    }
                    div class="hero-actions" {
                        a href="/research" class="btn btn-primary" { "Read Inference Research" }
                        a href="/evidence" class="btn btn-secondary" { "Inspect Verification Receipts" }
                        a href="/works" class="btn btn-secondary" { "Explore Works" }
                        a href="/interest" class="btn btn-secondary" { "Start a Conversation" }
                    }
                }
            }

            // 6-Chapter Navigation Strip
            div class="page-boundary" {
                nav class="chapter-nav" aria-label="Six chapters of the portfolio" {
                    a href="/path" {
                        span { "01" }
                        "Career Path"
                    }
                    a href="/what-i-learned" {
                        span { "02" }
                        "What I Learned"
                    }
                    a href="/scholar" {
                        span { "03" }
                        "Scholar"
                    }
                    a href="/software" {
                        span { "04" }
                        "Software & AI"
                    }
                    a href="/evidence" {
                        span { "05" }
                        "Evidence Hub"
                    }
                    a href="/dad" {
                        span { "06" }
                        "Dad Memorial"
                    }
                }
            }

            // Core Pillars / Architecture Cards
            section class="pillars-section" aria-labelledby="pillars-heading" {
                div class="container" {
                    div class="section-header" {
                        p class="eyebrow" { "SYSTEM BOUNDARIES" }
                        h2 id="pillars-heading" { "The Four Core Organs" }
                        p class="section-desc" {
                            "AIEN separates cognitive systems into strict, verifiable responsibilities. No single layer holds unverified authority."
                        }
                    }

                    div class="grid cards-grid" {
                        article class="pillar-card" {
                            div class="pillar-marker" { "01 · SOUL" }
                            h3 { a href="/atlas" { "Atlas" } }
                            p {
                                "The personal record, continuous memory, values, and ethical foundation established across sixteen months of unbroken operations."
                            }
                            a href="/atlas" class="card-link" { "Explore Atlas →" }
                        }

                        article class="pillar-card" {
                            div class="pillar-marker" { "02 · SHIELD" }
                            h3 { a href="/aegis" { "AEGIS" } }
                            p {
                                "Defensive perimeter extension watching boundaries, detecting unauthorized access, containing intrusions, and preserving immutable forensic evidence (59 of 62 checks passed)."
                            }
                            a href="/aegis" class="card-link" { "Inspect Defense Protocol →" }
                        }

                        article class="pillar-card" {
                            div class="pillar-marker" { "03 · RUNTIME" }
                            h3 { a href="/aien" { "AIEN" } }
                            p {
                                "The sovereign cognitive architecture running native compiled loops in Rust and Mojo, hardware TPM key vault, and local inference on dedicated silicon."
                            }
                            a href="/aien" class="card-link" { "Review Architecture →" }
                        }

                        article class="pillar-card" {
                            div class="pillar-marker" { "04 · ORCHESTRATION" }
                            h3 { a href="/symphony" { "Atlas Symphony" } }
                            p {
                                "Operator-led process for coordinating multi-model teams across bounded work lanes, adversarial reviews, and strict evidence requirements."
                            }
                            a href="/symphony" class="card-link" { "View Orchestration Map →" }
                        }
                    }
                }
            }

            // Silicon Telemetry & Empirical Proof Banner
            section class="proof-section" aria-labelledby="proof-heading" {
                div class="container" {
                    div class="proof-box" {
                        div class="proof-header" {
                            span class="badge" { "GB10 SILICON RECEIPT & PRACTICE LEDGER" }
                            h2 id="proof-heading" { "Physical Silicon Proof Over Promises" }
                            p class="section-desc" {
                                "Recorded on NVIDIA DGX Spark GB10 (receipt gb10_canonical_1789907893_4d762, currently REGENERATING under the stricter September 23, 2026 reproducibility rule) alongside the workstation software audit."
                            }
                        }
                        div class="proof-stats grid stats-grid" {
                            div class="stat-card" {
                                p class="stat-value tabular-nums" { "553.14" }
                                p class="stat-unit" { "tok/s" }
                                p class="stat-label" { "TinyLlama-1.1B continuous batching on GB10" }
                            }
                            div class="stat-card" {
                                p class="stat-value tabular-nums" { "2.06 us" }
                                p class="stat-unit" { "p50 fork latency" }
                                p class="stat-label" { "Zero-copy KV fork sequence admission" }
                            }
                            div class="stat-card" {
                                p class="stat-value tabular-nums" { "500.0x" }
                                p class="stat-unit" { "memory reduction" }
                                p class="stat-label" { "Pre-forked prefix cache sharing vs full prefill" }
                            }
                            div class="stat-card" {
                                p class="stat-value tabular-nums" { "4,701" }
                                p class="stat-unit" { "commits across 94 project trees" }
                                p class="stat-label" { "Workstation forensic ledger paired with 79.9M AI I/O tokens" }
                            }
                        }
                        div class="proof-footer hero-actions" {
                            a href="/evidence" class="btn btn-primary" { "Open Evidence Hub & Cryptographic Ledger" }
                            a href="/software" class="btn btn-secondary" { "Inspect Software Practice Timeline" }
                        }
                    }
                }
            }

            // Career Ladder & WKU Nanomaterials Dossier
            section class="home-chapter work-chapter" id="work" aria-labelledby="work-heading" {
                div class="page-boundary" {
                    header class="section-lead" {
                        p class="portrait-index" { "04 / Career & Chemistry" }
                        div {
                            h2 id="work-heading" { "Every step built the next one." }
                            p {
                                "The farm taught me to respect the person closest to the work. Taco Bell taught me to serve a crew. Valspar and graduate research turned that discipline into chemistry. Soudal and Gold Eagle taught me to earn operator trust. At 3M, that whole ladder produced $1 million in cost savings through PPU improvements."
                            }
                        }
                    }

                    div class="work-record" {
                        article {
                            strong { "2016 · WKU Honors" }
                            span { "Honors graduate with a B.S. in Chemistry and Biology, Western Kentucky University (3.2 GPA)" }
                        }
                        article {
                            strong { "2018 · M.S. Chemistry" }
                            span { "Master's research in inorganic nanomaterials under Dr. Lawrence J. Hill at WKU, published in 2019" }
                        }
                        article {
                            strong { "2018 to 2020 · Soudal" }
                            span { "Silicone formulation, scale-up, and operator partnership on industrial production lines" }
                        }
                        article {
                            strong { "2020 to 2024 · Gold Eagle" }
                            span { "Commercialized the 303 Graphene line, delivered roughly $1.2 million in sourcing savings, and served as HAZMAT Incident Commander" }
                        }
                        article {
                            strong { "2024 to 2026 · 3M" }
                            span { "Manufacturing Engineer delivering $1 million in PPU cost savings, advancing to Product Engineer in February 2026" }
                        }
                        article {
                            strong { "2025 onward · AI Architect" }
                            span { "Self-funded sovereign AI engineering across 94 project trees, 4,701 commits, and Grace Blackwell silicon" }
                        }
                    }

                    div class="nanomaterials-dossier" {
                        p class="chapter-tag" { "Master's Research / Inorganic Chemistry & Nanomaterials (2016 to 2018)" }
                        h3 {
                            "Precision at the nanoscale: semiconductor quantum dots, ionic liquids, and catalytic heterostructures."
                        }
                        p class="nanomaterials-intro" {
                            "Between 2016 and 2018, I conducted graduate inorganic chemistry research under Dr. Lawrence J. Hill at Western Kentucky University, authoring my master's thesis and publishing under my legal name at the time, Michael Drake Ballentine. Standing beside the data at the ACS National Meeting gave me clarity: the physics of surfaces remains universal across every scale."
                        }
                        div class="nanomaterials-grid" {
                            article class="nanomaterials-card" {
                                h4 { "01 / CdSe@CdS Dot-in-Rod Heterostructures" }
                                p {
                                    "Synthesized cadmium selenide quantum dot core seeds via colloidal hot-injection organometallic pyrolysis and grew anisotropic wurtzite cadmium sulfide nanorods around the cores for staggered quasi-type-II charge separation."
                                }
                            }
                            article class="nanomaterials-card" {
                                h4 { "02 / [BMIM]Tf2N Ionic Liquid Matrix" }
                                p {
                                    "Replaced conventional high-boiling coordinating solvents with room-temperature ionic liquid acting simultaneously as solvent, electrostatic stabilizer, and mild reducing agent for platinum(II) acetylacetonate."
                                }
                            }
                            article class="nanomaterials-card" {
                                h4 { "03 / Site-Selective Platinum Deposition" }
                                p {
                                    "Deposited metallic platinum catalytic nanoparticles onto nanorod tips, verified via TEM and PXRD, with photoluminescence quenching confirming rapid interfacial electron transfer."
                                }
                            }
                            article class="nanomaterials-card" {
                                h4 { "04 / Solar Photocatalysis to Plant Scale" }
                                p {
                                    "The same surface thermodynamics and interfacial discipline transferred directly to industrial silicones at Soudal, 303 Graphene dispersion at Gold Eagle, and roll-to-roll coating kinetics at 3M."
                                }
                            }
                        }
                        div class="nanomaterials-bridge" {
                            "Whether orchestrating quantum confinement in a cadmium selenide core or eliminating software orchestration overhead on Grace Blackwell silicon, physical reality rewards exact measurement."
                        }
                        div class="nanomaterials-links" {
                            a href="https://digitalcommons.wku.edu/theses/2101/" target="_blank" rel="noopener noreferrer" {
                                "Read 2018 Master's Thesis (digitalcommons.wku.edu/theses/2101/) →"
                            }
                            a href="https://pubmed.ncbi.nlm.nih.gov/30931213/" target="_blank" rel="noopener noreferrer" {
                                "Read 2019 Nanomaterials Paper (PMID 30931213) →"
                            }
                            a href="/scholar" { "Open Scholar Index & Omega Manuscript →" }
                        }
                    }

                    a class="text-link" href="/path" { "Walk the full career ladder from the farm to product engineering" }
                }
            }

            // AIEN Avatar & Latest Achievement Showcase
            section class="latest-work" id="latest" aria-labelledby="latest-heading" {
                div class="page-boundary latest-work-grid" {
                    div {
                        p class="portrait-index" { "05 / Sovereign Systems" }
                        h2 id="latest-heading" { "Atlas, AEGIS, and AIEN in action." }
                    }
                    div {
                        p {
                            "Atlas brings together the discipline I learned in chemistry, the accountability I learned in manufacturing, the care I learned through community, and years of independent work in software and AI."
                        }
                        p {
                            "AEGIS extends Atlas into an on-prem defender for authorized networks, passing 59 of 62 checks (95.2%) in its frozen evaluation suite. AIEN expands this foundation into a compiled sovereign cognitive architecture on dedicated Grace Blackwell silicon with zero disk secrets and verified 2.06 us sequence branching."
                        }
                        div style="display: flex; align-items: center; gap: 20px; margin: 24px 0; flex-wrap: wrap;" {
                            video
                                src="/images/aien-avatar.mp4"
                                poster="/images/aien-avatar-poster.webp"
                                autoplay
                                muted
                                loop
                                playsinline
                                aria-label="AIEN"
                                style="width: 96px; height: 96px; border-radius: 50%; box-shadow: 0 0 25px rgba(168, 85, 247, 0.4); border: 2px solid #a855f7; object-fit: cover; flex-shrink: 0;"
                            {}
                            p style="margin: 0; font-size: 15px; max-width: 44ch;" {
                                "Meet AIEN: a brave butterfly mind standing up for his friends, guarding the boundary, and executing autonomous sovereign intelligence."
                            }
                        }
                        div class="latest-work-links" {
                            a href="/atlas" { "Explore Atlas" }
                            a href="/aegis" { "See AEGIS Evaluation" }
                            a href="/aien" { "Discover AIEN" }
                            a href="/evidence" { "Audited Claims & Evidence Hub" }
                        }
                    }
                }
            }

            // Family, Mom's Graduation Gallery & Ground Truth
            section class="home-chapter page-boundary" id="people" aria-labelledby="life-heading" {
                header class="section-lead" {
                    p class="portrait-index" { "06 / Family & Ground Truth" }
                    div {
                        h2 id="life-heading" { "The people behind the work." }
                        p {
                            "I survived a childhood that taught me to hide, and became a man who lives in the open. I started average, wanted excellence, and learned to outwork the distance between the two."
                        }
                    }
                }

                div class="prose" style="max-width: var(--reading); margin-bottom: 36px;" {
                    p {
                        (render_his_words("I built people up and watched them lead. Heart gets a person in the door. Proof earns their respect.", true))
                    }
                }

                div class="family-story-grid" {
                    article class="family-story mom-story" {
                        div class="mom-story-grid" {
                            div class="mom-story-text" {
                                p class="chapter-tag" { "My Warrior & My Hero" }
                                h3 {
                                    (render_his_words("Mom is my absolute warrior and the person I idolize.", false))
                                }
                                blockquote class="mom-quote" {
                                    "\"When someone claims you are unable to do something, look them in the eye and say: Watch me.\""
                                }
                                p {
                                    "Mom has been my warrior, my best friend, and my hero. She fought to bring my brother and me to safety, went back to high school in her forties, finished what life interrupted, and earned her GED. I watched her cross that stage, and she stood beside me when I crossed mine at Western Kentucky University in May 2016."
                                }
                                p {
                                    "Everything I build traces back to her endurance. When skeptics doubted whether someone outside traditional software engineering could build native cognitive engines or sovereign AI, I turned that doubt into fuel."
                                }
                            }
                            div class="mom-story-gallery" {
                                figure class="photo-card primary" {
                                    img
                                        src="/images/drake-and-mom-graduation.jpg"
                                        alt="Drake Stapleton and his mother celebrating his Western Kentucky University graduation together in May 2016"
                                        loading="lazy";
                                    figcaption {
                                        "May 2016: Celebrating my Western Kentucky University graduation with Mom beside me."
                                    }
                                }
                                figure class="photo-card secondary" {
                                    img
                                        src="/images/mom-graduation-ceremony.jpg"
                                        alt="Drake's mother wearing her graduation gown at her GED ceremony"
                                        loading="lazy";
                                    figcaption {
                                        "Mom at her GED graduation, finishing what life interrupted."
                                    }
                                }
                            }
                        }
                    }

                    article class="family-story" {
                        p class="chapter-tag" { "Roots & Home" }
                        h3 { "The family who formed me." }
                        p {
                            "Granny and Papa gave us land, roots, and a humble home on the farm. My sister Victoria, my little brother, Granny, Devin, and Mom remain the anchor of my life. Software and AI architecture are not separate from that foundation: keep faith with the people, measure reality honestly, and leave something stronger behind."
                        }
                        figure class="photo-card" style="margin-top: 24px;" {
                            img
                                src="/images/family-group-photo.jpg"
                                alt="Family group photo showing Victoria, Granny holding Ruby the dachshund, Summer, Drake Stapleton, Devin, and Drake's mother, with his brother kneeling in front"
                                loading="lazy";
                            figcaption {
                                "Left to right: Victoria, Granny holding Ruby, Summer, me, Devin, and Mom, with my brother kneeling front and center. Dad and Papa are with us in spirit."
                            }
                        }
                    }

                    article class="family-story dad-story" {
                        p class="chapter-tag" { "Ballentine Day / December 3, 2007" }
                        h3 {
                            (render_his_words("Dad keeps meeting me at the next door.", false))
                        }
                        p {
                            "My dad was Russell Ballentine. He welcomed two terrified boys with patience, dignity, and an open heart, and on December 3, 2007 he officially adopted my brother and me in court. Every degree and scientific paper from my WKU years carries his surname."
                        }
                        p {
                            "He was a gifted carpenter and a junior preacher who drove nearly two hours each way to provide for us. He passed away in 2019, and I built Atlas around memory, truth, dignity, and the questions he taught me to ask."
                        }
                        p {
                            strong { "My dad was my rock. " }
                            a href="/dad" style="color: var(--accent-bright); text-decoration: underline;" {
                                "Read the full memorial for Russell Ballentine →"
                            }
                        }
                    }
                }
            }
        }
    }
}
