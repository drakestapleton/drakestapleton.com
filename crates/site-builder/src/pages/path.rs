use maud::{html, Markup};
use crate::components::voicemark::render_his_words;

struct PreAtlasAttempt<'a> {
    num: &'a str,
    title: &'a str,
    scope: &'a str,
    href: &'a str,
    lesson: &'a str,
}

const PRE_ATLAS_ATTEMPTS: &[PreAtlasAttempt<'static>] = &[
    PreAtlasAttempt {
        num: "01",
        title: "2025 Foundations",
        scope: "First production ledgers & workflows",
        href: "/works/foundations-2025",
        lesson: "Early billing, CRM, and ledger software taught me that prompt glue breaks without durable data models and explicit accounting invariants.",
    },
    PreAtlasAttempt {
        num: "02",
        title: "DHG, HiveMind & Toolbox",
        scope: "1,003 commits · 267k lines",
        href: "/works/dhg-hive",
        lesson: "Built community tooling and tested the HiveMind organization pattern on 21 July 2026, proving that lateral status notification must stay separate from command authority.",
    },
    PreAtlasAttempt {
        num: "03",
        title: "BeltBrain",
        scope: "234 commits · 141k lines",
        href: "/works/beltbrain",
        lesson: "Local-first inventory and planning decision engine showing that autonomous recommendations fail unless grounded in a strict system of record.",
    },
    PreAtlasAttempt {
        num: "04",
        title: "DefiantMob & MobDev / Panel Arena",
        scope: "250 commits · 94 merged PRs · 47.8M I/O tokens",
        href: "/works/defiantmob",
        lesson: "Live operator software and multi-provider debate workflows (4,895 OpenRouter calls in July 2026) that exposed the need for typed harnesses and independent review.",
    },
];

struct VideoRecord<'a> {
    kind: &'a str,
    date: &'a str,
    title: &'a str,
    body: &'a str,
    href: &'a str,
}

const FEATURED_VIDEOS: &[VideoRecord<'static>] = &[
    VideoRecord {
        kind: "303 Products video",
        date: "November 2020",
        title: "303 Graphene Nano Spray Coating Fights Water Spots",
        body: "Demonstrating how graphene coating surface-temperature behavior helps reduce water spotting.",
        href: "https://www.youtube.com/watch?v=W3Vu0DMH33E",
    },
    VideoRecord {
        kind: "303 Products video",
        date: "December 2021",
        title: "303 Graphene Detailer | Breaking Down The Science",
        body: "Explaining how graphene oxide supports gloss, slickness, and protection between washes.",
        href: "https://www.youtube.com/watch?v=uUOqqFfGWvc",
    },
    VideoRecord {
        kind: "Television commercial",
        date: "March 2022",
        title: "303 Graphene | 2022 TV Commercial",
        body: "The 303 Graphene television spot that coworkers recognized after I joined 3M.",
        href: "https://www.youtube.com/watch?v=lReSVK2uXGc",
    },
    VideoRecord {
        kind: "303 Products video",
        date: "June 2022",
        title: "Science Behind 303 Marine Graphene Nano Spray Coating",
        body: "Explaining the chemistry behind the marine formulation and its exterior protection.",
        href: "https://www.youtube.com/watch?v=HLax_gGsZyQ",
    },
    VideoRecord {
        kind: "303 Products video",
        date: "February 2023",
        title: "Ceramic vs. Graphene: Breaking Down the Science",
        body: "Comparing ceramic and graphene detailing chemistries and their behavior on surfaces.",
        href: "https://www.youtube.com/watch?v=Jvgj2LdPpXA",
    },
    VideoRecord {
        kind: "303 Products video",
        date: "March 2023",
        title: "303 Ceramics: Science Behind SiO2 Products",
        body: "Breaking down the product science behind 303 Spray & Rinse Ceramic Sealant and Slick Shine.",
        href: "https://www.youtube.com/watch?v=B-XLum3HIwY",
    },
];

pub fn render_path_page() -> Markup {
    html! {
        div class="wrap portrait-wrap path-page" {
            header class="path-header" {
                p class="portrait-index" { "CAREER & LIFE PATH · RED TUTTLE RD TO 3M" }
                h1 { "Every step taught me how to take the next one." }
                div class="portrait-deck" {
                    p {
                        "Each job became part of one climb. I carried Red Tuttle Rd into Taco Bell, service leadership into the laboratory, nanomaterial discipline into chemical manufacturing, and operator trust into every engineering system after that."
                    }
                }
            }

            section class="path-ladder-thesis" aria-labelledby="path-ladder-heading" {
                p class="portrait-index" { "The ladder" }
                h2 id="path-ladder-heading" { "The $1 million at 3M began long before I joined 3M." }
                p {
                    "It began in a humble farm home on Red Tuttle Rd, moved through the Taco Bell line and the Valspar laboratory, gained scientific rigor at Western Kentucky University, learned floor partnership at Soudal, and deepened through formulation and HAZMAT command at Gold Eagle. By the time I led PPU improvements at 3M, every earlier rung was already in the room with me."
                }
            }

            section class="path-timeline" aria-label="Eight-stage career history" {
                // Stage 01: Farm
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "01" }
                        p class="path-years" { "Foundation · Red Tuttle Rd, TN" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "Red Tuttle Rd taught me to respect the person closest to the work" }
                        p {
                            "I grew up in a humble farm home on Red Tuttle Rd, a dark country road in Tennessee where Papa paid out of his own pocket to put up a streetlight so his grandsons would be safe walking in the dark. Real care did not make speeches about safety. It turned a light on so you could see the road yourself."
                        }
                        p {
                            "Practical work mattered there, and every person doing it was visible. I learned that every useful task carries dignity, that the people carrying the work see what outsiders miss, and that trust begins when I am willing to work beside them."
                        }
                        div class="path-photo-pair" {
                            figure class="path-photo-card" {
                                img
                                    src="/images/hs-red-robe-family-2012.jpg"
                                    alt="Michael Drake in his red 2012 Westmoreland High School graduation robe holding his diploma beside Dad holding Summer and Mom on the green lawn"
                                    decoding="async";
                                figcaption { "May 2012: red graduation robe and diploma in the yard along Red Tuttle Rd with Dad, Summer, and Mom." }
                            }
                            figure class="path-photo-card" {
                                img
                                    src="/images/papa-red-grad-cap-2012.jpg"
                                    alt="Papa in his denim overalls sitting on the porch smiling while wearing Michael Drake's red 2012 high school graduation cap"
                                    decoding="async";
                                figcaption { "May 2012: Papa in his overalls on the porch wearing my red graduation cap." }
                            }
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Notice what people need, help before being asked, and carry every task I ask someone else to do."
                        }
                    }
                }

                // Stage 02: Taco Bell
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "02" }
                        p class="path-years" { "First Job" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "Team member to shift leader, Taco Bell" }
                        p {
                            "I worked my way from the line into shift leadership and stayed with Taco Bell after moving to Bowling Green for college. My first concern was whether my crew had everything they needed. I served them, became the fastest worker I could be, and carried every task I asked them to do. Gina became one of the best mentors I have ever had."
                        }
                        blockquote {
                            "\"Remember, Michael: at the end of the day, when you clock out and go home, it's just tacos.\""
                            cite { "Gina, my Taco Bell mentor" }
                        }
                        p class="path-quote-note" {
                            "I still hear her advice when industrial or engineering pressure rises: keep perspective, serve the people, and solve the next problem."
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Turned the farm lesson into leadership practice: trust is earned in the work and carries farther than any title."
                        }
                    }
                }

                // Stage 03: WKU Chemistry & Nanorods
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "03" }
                        p class="path-years" { "2012 - 2018 · WKU" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "B.S. Chemistry & Biology (2016) and M.S. Nanomaterials (2018)" }
                        p {
                            "I completed my B.S. in Chemistry and Biology with honors (3.2 GPA) at Western Kentucky University in 2016. In 2018, researching under Dr. Lawrence J. Hill, I earned my M.S. in Chemistry synthesizing colloidal cadmium selenide (CdSe) quantum dot seeds and growing anisotropic cadmium sulfide (CdS) nanorods to form CdSe@CdS dot-in-rod quasi-type-II heterostructures."
                        }
                        p {
                            "Using [BMIM]Tf2N room-temperature ionic liquid as solvent, ligand, and reducing agent, I deposited platinum nanoparticles onto semiconductor nanorod tips, characterized charge dynamics via TEM, PXRD, and photoluminescence quenching, and presented at the American Chemical Society (ACS) National Meeting while navigating autism and ADHD."
                        }
                        figure class="path-photo-card is-single" {
                            img
                                src="/images/wku-grad-dad-mom-2016.jpg"
                                alt="Dad Russell Ballentine, Michael Drake in his WKU cap, gown, and Honors stole holding the red WKU Class of 2016 banner, and Mom outside E.A. Diddle Arena"
                                decoding="async";
                            figcaption { "May 14, 2016 outside E.A. Diddle Arena: Dad, me holding the red WKU Class of 2016 banner, and Mom." }
                        }
                        div class="path-chapter-links" {
                            a href="/wku" {
                                "Explore the WKU Chapter"
                            }
                            a href="https://digitalcommons.wku.edu/theses/2101/" target="_blank" rel="noreferrer" {
                                "Read 2018 M.S. Thesis (TopSCHOLAR)"
                            }
                            a href="https://pubmed.ncbi.nlm.nih.gov/30931213/" target="_blank" rel="noreferrer" {
                                "Read 2019 Beilstein Paper (PubMed)"
                            }
                            a href="/scholar" {
                                "Visit Scholar Publications"
                            }
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Scientific rigor under measurement: turning uncertainty into controlled synthesis, spectroscopy, and reproducible evidence."
                        }
                    }
                }

                // Stage 04: Valspar & Soudal
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "04" }
                        p class="path-years" { "2016 - May 2020" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "Valspar Laboratory Internship and R&D Chemist at Soudal" }
                        p {
                            "My Valspar internship connected work ethic directly to coatings chemistry, color matching, and sample discipline. "
                            (render_his_words("I was the eager little lab rat, making samples and trying to get every detail right.", false))
                        }
                        p {
                            "From July 2018 to May 2020 as an R&D Chemist at Soudal, I formulated and scaled silicone products, supported quality systems and UL certification, coordinated with Soudal's Belgian headquarters, and learned on the production floor that operators see process drift long before lab metrics show it."
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Connected laboratory formulation with plant-floor reality: a formula only works if production operators can run it reliably."
                        }
                    }
                }

                // Stage 05: Gold Eagle Co. (303 Graphene & HAZMAT)
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "05" }
                        p class="path-years" { "May 2020 - Mar 2024" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "R&D Chemist, Gold Eagle Co. · 303 Graphene & HAZMAT Commander" }
                        p {
                            "At Gold Eagle in Chicago, I approached improvement from the formulation side: developing and commercializing products across the 303 Graphene line, explaining product chemistry publicly on camera, training teams, serving as HAZMAT Incident Commander, and qualifying alternate raw materials during COVID-era supply chain disruption to deliver roughly $1.2 million in documented sourcing savings."
                        }
                        div class="path-chapter-links" {
                            a href="https://www.goldeagle.com/303-graphene/" target="_blank" rel="noreferrer" {
                                "See the 303 Graphene product line"
                            }
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Joined formulation chemistry, supply-chain resilience, emergency safety command, and public technical communication."
                        }
                    }
                }

                // Stage 06: 3M Manufacturing Engineer
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "06" }
                        p class="path-years" { "Mar 2024 - Feb 2026" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "Manufacturing Engineer, 3M · $1,000,000 PPU Cost Savings" }
                        p {
                            "Returning to Springfield, Missouri, I led PPU cost improvements through manufacturing change control, workflow mapping, line balancing, standard work, and operator partnership. Because earlier years had taught me to listen beside the line, operators trusted me enough to point directly to where processes slowed, jammed, or wasted material, yielding $1,000,000 in documented PPU savings."
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Proved that operator trust plus systematic engineering turns floor observations into measurable million-dollar process performance."
                        }
                    }
                }

                // Stage 07: 3M Product Engineer
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "07" }
                        p class="path-years" { "3M Engineer · Since 2024" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "3M Engineer since 2024 (Current Role)" }
                        p {
                            "I have been a 3M Engineer since 2024. After delivering $1,000,000 in documented PPU cost savings as a Manufacturing Engineer, a February 2026 role move unified both sides of my industrial background: improving product chemistry and specifications alongside manufacturing reliability, PPU efficiency, and operator ergonomics."
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Combined formulation mastery and manufacturing process control inside one engineering seat."
                        }
                    }
                }

                // Stage 08: AI Architect
                article class="path-chapter" {
                    div class="path-rung-meta" {
                        span class="path-rung-number" aria-hidden="true" { "08" }
                        p class="path-years" { "2023 - Present" }
                    }
                    div class="path-chapter-copy" {
                        h2 { "AI Architect & Independent Systems Builder" }
                        p {
                            "Alongside my industrial career, I progressed from February 2023 cosmology and continuity prompts into 4,701 commits across 94 project trees, shipping production operator software, multi-model Symphony orchestration, AEGIS defense containment, and compiled native Rust inference on NVIDIA DGX Spark Grace Blackwell GB10 silicon."
                        }
                        div class="path-chapter-links" {
                            a href="/atlas" { "Explore Atlas Architecture" }
                            a href="/software" { "View Software Ledger" }
                            a href="/evidence" { "Inspect Evidence Hub" }
                        }
                        p class="path-step-bridge" {
                            strong { "What this step built" }
                            "Carried industrial verification discipline into AI: fail-closed gates, explicit receipts, and accountable human authority."
                        }
                    }
                }
            }

            // Dual-Improvement Record
            section class="path-resistance path-dual-improvement" aria-labelledby="dual-improvement-heading" {
                p class="portrait-index" { "Dual-improvement record" }
                h2 id="dual-improvement-heading" { "I improve both the product and the process that makes it." }
                div class="path-capability-grid" {
                    article {
                        p class="capability-label" { "Gold Eagle · Formulation Improvement" }
                        div class="capability-result" {
                            strong { "$1.2M" }
                            span { "documented sourcing savings" }
                        }
                        h3 { "Formulation-Led Commercialization" }
                        p {
                            "Used formulation chemistry, bench validation, alternate raw-material qualification, and technical communication to launch 303 Graphene products and defend supply continuity."
                        }
                    }
                    article {
                        p class="capability-label" { "3M · PPU Process Improvement" }
                        div class="capability-result" {
                            strong { "$1M" }
                            span { "PPU improvement savings" }
                        }
                        h3 { "Process-Led Manufacturing Gains" }
                        p {
                            "Used workflow mapping, line balancing, standard work, change control, and direct operator collaboration to eliminate waste on high-volume production lines."
                        }
                    }
                }
                p class="capability-summary" {
                    "Gold Eagle proved formulation-led impact. 3M proved process-led PPU impact. Combining both is the discipline I carry into software and AI systems."
                }
            }

            // 4 Documented Pre-Atlas Attempts
            section class="path-resistance" aria-labelledby="pre-atlas-heading" {
                p class="portrait-index" { "Four pre-Atlas attempts" }
                h2 id="pre-atlas-heading" { "Four systems built before Atlas earned its name." }
                p {
                    "Atlas did not appear in one leap. Four earlier production and prototype systems exposed the failure modes that forced typed policies, isolated work lanes, and verifiable memory."
                }
                div class="grid2" style="margin-top: 28px;" {
                    @for attempt in PRE_ATLAS_ATTEMPTS {
                        article class="card" {
                            p class="kind" { "ATTEMPT " (attempt.num) " · " (attempt.scope) }
                            h3 { (attempt.title) }
                            p { (attempt.lesson) }
                            a class="portrait-inline-link" href=(attempt.href) style="margin-top: 12px;" {
                                "Read work record"
                            }
                        }
                    }
                }
            }

            // 303 Graphene On-Camera Chemistry Record (Zero third-party images)
            section class="path-media" aria-labelledby="graphene-media-title" {
                p class="portrait-index" { "The chemist on camera" }
                div class="path-media-intro" {
                    div {
                        h2 id="graphene-media-title" { "Gold Eagle gave me a product line and a microphone." }
                        p {
                            "I formulated products for the 303 Graphene line and became one of the chemists trusted to explain the science publicly across product videos and national television spots. When I joined 3M in 2024, coworkers walked up with the same sentence."
                        }
                    }
                    blockquote { "\"I saw you on TV last night.\"" }
                }
                div class="path-video-grid" {
                    @for video in FEATURED_VIDEOS {
                        a class="path-video-card" href=(video.href) target="_blank" rel="noreferrer" {
                            div {
                                p class="path-video-meta" { (video.kind) " / " (video.date) }
                                h3 { (video.title) }
                                p { (video.body) }
                                span { "Watch on YouTube ->" }
                            }
                        }
                    }
                }
            }

            // Drive behind the grades + Six Sigma 4th attempt
            section class="path-resistance" aria-labelledby="education-drive" {
                p class="portrait-index" { "The drive behind the grades" }
                h2 id="education-drive" { "Support gave relentless effort room to compound." }
                div class="path-memory-grid" {
                    article {
                        span { "01" }
                        h3 { "High school: 3.92" }
                        p {
                            "Football, honors classes, autism, and ADHD made every result hard-earned. I returned to the rep, the page, and the problem until the work added up."
                        }
                    }
                    article {
                        span { "02" }
                        h3 { "Undergraduate: 3.2 & Honors" }
                        p {
                            "Through eleven years from age thirteen until marrying Devin in 2018, I went by Michael Drake Ballentine, carrying the name Dad gave me when he chose to adopt my brother and me."
                        }
                    }
                    article {
                        span { "03" }
                        h3 { "Graduate school: Becoming Drake" }
                        p {
                            "Diagnosed with ADHD and ASD, supported with quiet rooms and time to think deeply, I synthesized nanomaterials, defended my thesis, and accelerated from there."
                        }
                    }
                }
            }

            section class="path-resistance path-failure" aria-labelledby="failure-heading" {
                p class="portrait-index" { "What failure taught me" }
                h2 id="failure-heading" { "Each hit became another attempt." }
                div class="path-failure-grid" {
                    div class="path-failure-copy" {
                        p {
                            (render_his_words("I have spent my life competing, doing my best, and watching the result land short of what I wanted.", false))
                            " Effort gives a chance rather than a promise, forcing a choice between treating a miss as a verdict or treating it as information."
                        }
                        p {
                            "The farm taught me to finish the work in front of me. Football taught me to get up after contact. Chemistry taught me that an unsuccessful experiment still narrows the answer. Manufacturing taught me to turn a problem into a process. Software taught me to preserve every lesson so the next attempt begins farther ahead."
                        }
                    }
                    div class="attempt-card" {
                        strong { "4" }
                        h3 { "The fourth attempt passed." }
                        p {
                            (render_his_words("I failed the Six Sigma exam three times.", false))
                            " Each result proved that wanting the credential and earning it were different things. I studied again, returned for the fourth attempt, and passed."
                        }
                    }
                }
            }

            section class="portrait-closing compact" aria-labelledby="career-record-heading" {
                p class="portrait-index" { "Continue exploring" }
                h2 id="career-record-heading" { "The human story and verified record." }
                p {
                    "Read the principles distilled from these years on "
                    a href="/what-i-learned" { "What I Learned" }
                    ", visit the memorial for "
                    a href="/dad" { "Russell Ballentine" }
                    ", review academic citations on "
                    a href="/scholar" { "Scholar" }
                    ", or inspect the full "
                    a href="/evidence" { "Evidence Hub" }
                    "."
                }
                div class="portrait-actions" {
                    a class="portrait-link" href="/wku" { "WKU · On the Hill" }
                    a class="portrait-link quiet" href="/what-i-learned" { "What I Learned" }
                    a class="portrait-link quiet" href="/dad" { "Dad Memorial" }
                    a class="portrait-link quiet" href="/scholar" { "Scholar" }
                    a class="portrait-link quiet" href="/evidence" { "Evidence Hub" }
                }
            }
        }
    }
}
