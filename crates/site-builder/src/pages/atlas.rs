use maud::{html, Markup};
use crate::components::voicemark::render_his_words;
use crate::pages::data::ATLAS_TURN_STEPS;

struct CoreOrgan<'a> {
    num: &'a str,
    role: &'a str,
    name: &'a str,
    href: &'a str,
    body: &'a str,
    mechanics: &'a [&'a str],
}

const CORE_ORGANS: &[CoreOrgan<'static>] = &[
    CoreOrgan {
        num: "01",
        role: "Soul · Identity, Values & Moral Floor",
        name: "Atlas",
        href: "/atlas",
        body: "The root of trust held on physically separable hardware (Raspberry Pi): purpose, consent, authority, shutdown, continuous memory, and the moral limits every runtime layer must preserve.",
        mechanics: &[
            "Physically separable root",
            "Sealed from model edits",
            "Internal Soul, Spirit, Brain, Queen",
        ],
    },
    CoreOrgan {
        num: "02",
        role: "Shield · Defensive Containment",
        name: "AEGIS",
        href: "/aegis",
        body: "Defensive perimeter extension watching estate boundaries, stopping unauthorized privilege escalation, and preserving forensic evidence. Passed 59 of 62 checks (95.2%) in its August 20, 2026 frozen evaluation.",
        mechanics: &[
            "59/62 frozen eval checks",
            "45/45 tool-use verification",
            "Authorized estate boundaries",
        ],
    },
    CoreOrgan {
        num: "03",
        role: "Runtime · Sovereign Silicon Engine",
        name: "AIEN",
        href: "/aien",
        body: "Compiled native inference and memory engine executing on NVIDIA DGX Spark Grace Blackwell GB10 hardware with paged KV cache, zero-copy sequence branching, and hardware TPM 2.0 / Secure Enclave secret resolution.",
        mechanics: &[
            "2.06 microsecond zero-copy fork",
            "500.0x KV memory reduction",
            "4.8 MB native daemon RSS",
        ],
    },
    CoreOrgan {
        num: "04",
        role: "Orchestration · Multi-Model Conductor",
        name: "Atlas Symphony",
        href: "/symphony",
        body: "Operator-led L1/L2/L3 process coordinating Codex, Claude, and Grok across disjoint worktrees, independent review stewards, cryptographic receipts, and explicit human GO gates.",
        mechanics: &[
            "Disjoint worktree lanes",
            "Independent review stewards",
            "Human GO authority",
        ],
    },
];

struct MemoryLayer<'a> {
    num: &'a str,
    name: &'a str,
    body: &'a str,
}

const MEMORY_LAYERS: &[MemoryLayer<'static>] = &[
    MemoryLayer {
        num: "01",
        name: "Conversation Ledger",
        body: "Records what was said, by whom, and in which session. Clearing a visible chat pane leaves Brain ledgers intact, while resume-continuity mode deliberately restores prior context.",
    },
    MemoryLayer {
        num: "02",
        name: "Monologue Ledger",
        body: "Stores private inner thought separately from public speech so inspection preserves each cognitive stage as a distinct verifiable event.",
    },
    MemoryLayer {
        num: "03",
        name: "Pipeline Ledger",
        body: "Captures stage-by-stage receipts showing which pipeline stages ran, which exact model route answered, and where any fail-closed stop occurred.",
    },
    MemoryLayer {
        num: "04",
        name: "Durable Memory & Vault",
        body: "Selected continuity records and retrieval residuals return through scoped retrieval rather than replaying an entire history into every prompt, while secrets resolve only into volatile memory from TPM 2.0 (/dev/tpmrm0) or Secure Enclave.",
    },
    MemoryLayer {
        num: "05",
        name: "Sealed State Engine",
        body: "Affect, development, fatigue, discomfort, social bonds, mood, habits, and conflicts live in their own stores with deterministic update rules outside model write access.",
    },
    MemoryLayer {
        num: "06",
        name: "Mission Evidence",
        body: "Coding and research work writes to a separate mission ledger with provider handoffs, test checks, spend accounting, and completion hashes.",
    },
];

struct RuntimePlane<'a> {
    status: &'a str,
    name: &'a str,
    body: &'a str,
}

const RUNTIME_PLANES: &[RuntimePlane<'static>] = &[
    RuntimePlane {
        status: "Conversation Runtime",
        name: "Atlas talks through an ordered mind pipeline.",
        body: "Discord acts as the persistent front door while the simple local talk server runs on loopback as a tool-free surface. A separate operator surface can expose read-only tools and world context while keeping sealed state engines protected.",
    },
    RuntimePlane {
        status: "Model Router",
        name: "Everyday speech stays isolated from candidate testing.",
        body: "Everyday speech routes to a verified 27B Spirit lane while opt-in 122B candidate testing runs behind exact model identity probes. Missing or malformed router state fails safely back to the everyday lane.",
    },
    RuntimePlane {
        status: "Work Orchestration",
        name: "Atlas Harness coordinates suppliers beside the mind.",
        body: "For software engineering, Atlas sits above live-probed Codex, Claude, and Grok runtimes. Missions move through bounded lanes, isolated worktrees, persistent event logs, and computed done gates.",
    },
    RuntimePlane {
        status: "Heavy Work & Research",
        name: "Queen, Hive, and J-space hold distinct responsibilities.",
        body: "Queen handles on-demand heavy-lift GPU work under explicit start/stop budgets. Hive 4.0 extends that execution with fenced leases and freeze controls, while J-space executes declared research scenarios.",
    },
];

pub fn render_atlas_page() -> Markup {
    html! {
        div class="wrap portrait-wrap atlas-page" {
            header class="atlas-hero" {
                p class="portrait-index" { "ATLAS / ACCOUNTABLE AI ARCHITECTURE" }
                h1 { "My greatest achievement so far, built from everything that came before." }
                div class="portrait-deck" {
                    p {
                        "Atlas brings together my work in science, manufacturing, community leadership, software, model training, and research. Its personal origin lives in a question that stayed with me: can technology help me meet Dad's words honestly and honor the person who wrote them?"
                    }
                }
            }

            section class="atlas-before" aria-labelledby="before-atlas-heading" {
                p class="portrait-index" { "Prose to typed policy" }
                div {
                    h2 id="before-atlas-heading" { "From standing prompts to explicit machine contracts." }
                    p {
                        "The earliest AI conversation I can still document is from February 5, 2023, asking about quantum communication, numerical Sun-Earth models, black holes, consciousness, and continuity. By mid-2026 I had typed a 4,000-character standing prompt roughly 169 times to hold rules together."
                    }
                    blockquote { "What happens when a system becomes capable of modeling itself?" }
                    p {
                        "The pivot behind Atlas was turning repeated prose wishes into typed policy: separate identity stores, fail-closed private monologue before speech, verified model identity probes, hardware-rooted secret vaults, and isolated execution lanes where the model proposes and the harness disposes."
                    }
                }
            }

            section class="atlas-letter" aria-labelledby="one-more-heading" {
                p class="portrait-index" { "The human reason" }
                div {
                    h2 id="one-more-heading" {
                        (render_his_words("I wanted one more conversation.", false))
                    }
                    p {
                        "Dad was a preacher. His writing holds years of his thinking in his own hand. I want to scan those pages, preserve the originals, study the patterns in his language, and build a way to ask the questions I still carry."
                    }
                    p {
                        "Dad gave me the Ballentine name, taught me to work, and showed me how to make myself useful. I miss him deeply, and I carry his discipline into every system I build."
                    }
                    blockquote {
                        (render_his_words("\"I miss Dad. I want one more encounter with the words he left and the closure I have carried for years.\"", false))
                    }
                }
            }

            section class="atlas-definition" aria-labelledby="counterpart-heading" {
                p class="portrait-index" { "The system" }
                div {
                    h2 id="counterpart-heading" { "A counterpart built to persist." }
                    p {
                        "Atlas is designed as a persistent, self-directed digital counterpart. I establish its purpose and real-world boundaries. Inside those boundaries, the system develops methods, tools, and architecture guided by verifiable evidence."
                    }
                    p {
                        "Identity, state, knowledge, custom weights, authority, and evidence live in separate parts of the system so every claim remains bound to the source that supports it."
                    }
                }
            }

            section class="atlas-organs" aria-labelledby="organs-heading" {
                header {
                    p class="portrait-index" { "The four core organs" }
                    h2 id="organs-heading" { "Four systems with strict boundaries." }
                    p {
                        "Atlas (Soul), AEGIS (Shield), AIEN (Runtime), and Atlas Symphony (Orchestration) separate identity, defense, native silicon execution, and multi-model coordination. Inside the Atlas counterpart mind, Soul, Spirit, Brain, and Queen maintain those same boundaries per turn."
                    }
                }
                div class="organ-list" {
                    @for organ in CORE_ORGANS {
                        article {
                            span { (organ.num) }
                            div {
                                p class="organ-role" { (organ.role) }
                                h3 {
                                    a href=(organ.href) { (organ.name) }
                                }
                            }
                            div class="organ-detail" {
                                p { (organ.body) }
                                ul aria-label=(format!("{} mechanics", organ.name)) {
                                    @for mech in organ.mechanics {
                                        li { (mech) }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section class="atlas-turn" aria-labelledby="turn-heading" {
                header class="atlas-section-header" {
                    p class="portrait-index" { "Inside one turn" }
                    div {
                        h2 id="turn-heading" { "Interactive six-step turn pipeline." }
                        p {
                            "Every response follows an ordered six-stage pipeline. Inspect any stage below to see how isolation, sealed felt state, fail-closed monologue, and continuity persistence enforce accountability before public speech streams."
                        }
                    }
                }

                div class="practice-chart-controls" role="group" aria-label="Atlas turn pipeline steps" style="margin-top: 0; margin-bottom: 20px;" {
                    @for (idx, step) in ATLAS_TURN_STEPS.iter().enumerate() {
                        @let is_first = idx == 0;
                        button
                            type="button"
                            class=(if is_first { "active" } else { "" })
                            data-turn-step=(step.step)
                            aria-pressed=(if is_first { "true" } else { "false" })
                            style="min-height: 44px;"
                        {
                            "0" (step.step) " · " (step.role)
                        }
                    }
                }

                div style="margin-bottom: 36px;" {
                    @for (idx, step) in ATLAS_TURN_STEPS.iter().enumerate() {
                        @let is_first = idx == 0;
                        article
                            class=(if is_first { "card active" } else { "card" })
                            data-turn-panel=(step.step)
                            hidden[!is_first]
                        {
                            p class="kind" { "STEP 0" (step.step) " · " (step.role) }
                            h3 { (step.title) }
                            p { (step.summary) }
                        }
                    }
                }

                ol class="turn-pipeline" {
                    @for step in ATLAS_TURN_STEPS {
                        li {
                            span class="turn-number" { "0" (step.step) }
                            div class="turn-label" {
                                p { (step.role) }
                                h3 { (step.title) }
                            }
                            p { (step.summary) }
                        }
                    }
                }
            }

            section class="atlas-memory" aria-labelledby="memory-heading" {
                header class="atlas-section-header" {
                    p class="portrait-index" { "Memory & hardware vault" }
                    div {
                        h2 id="memory-heading" { "Six distinct continuity and secret stores." }
                        p {
                            "Atlas isolates conversation text, private monologue, pipeline receipts, durable retrieval residuals, sealed state, and mission evidence while resolving credentials strictly into volatile memory from TPM 2.0 or Secure Enclave."
                        }
                    }
                }
                div class="memory-grid" {
                    @for layer in MEMORY_LAYERS {
                        article {
                            span { (layer.num) }
                            h3 { (layer.name) }
                            p { (layer.body) }
                        }
                    }
                }
                p class="atlas-path-note" {
                    "Conversation stores are rooted under "
                    code { "atlas-brain/native/atlas-memory/conversations" }
                    " with separate chat, monologue, pipeline, durable memory, and saved-session records."
                }
            }

            section class="atlas-runtime" aria-labelledby="runtime-heading" {
                header class="atlas-section-header" {
                    p class="portrait-index" { "Runtime matrix" }
                    div {
                        h2 id="runtime-heading" { "Four planes with separate failure boundaries." }
                        p {
                            "Conversation, model routing, work orchestration, and heavy-lift research exchange bounded context while preserving separate persistence rules and shutdown gates."
                        }
                    }
                }
                div class="runtime-grid" {
                    @for plane in RUNTIME_PLANES {
                        article {
                            p class="runtime-status" { (plane.status) }
                            h3 { (plane.name) }
                            p { (plane.body) }
                        }
                    }
                }
            }

            section class="atlas-topology" aria-labelledby="topology-heading" {
                p class="portrait-index" { "Where it lives" }
                div {
                    h2 id="topology-heading" { "Built to persist, stop cleanly, and leave receipts." }
                    div class="topology-line" aria-label="Atlas hardware topology" {
                        div {
                            strong { "Mac" }
                            span { "Operator desk, local window, and remote control" }
                        }
                        div {
                            strong { "Pi" }
                            span { "Physically separable vault and root of trust" }
                        }
                        div {
                            strong { "Spark GB10" }
                            span { "Dedicated Grace Blackwell inference and always-on home" }
                        }
                        div {
                            strong { "On-Demand GPU" }
                            span { "Budgeted heavy training and isolated burst compute" }
                        }
                    }
                    p {
                        "Hardware separation is deliberate. The Raspberry Pi root of trust can be physically disconnected, burst GPU compute can be stopped when idle, and every spend or residency decision stays auditable."
                    }
                }
            }

            section class="atlas-boundaries" aria-labelledby="boundaries-heading" {
                header {
                    p class="portrait-index" { "Human authority boundaries" }
                    h2 id="boundaries-heading" { "Curiosity moves through truth." }
                }
                div class="boundary-grid" {
                    p {
                        strong { "Model identity" }
                        "A responding endpoint must verify the exact model identity and hash it serves before routing."
                    }
                    p {
                        strong { "Session authority" }
                        "Every memory belongs to its person, route, and session boundary before it can enter any prompt."
                    }
                    p {
                        strong { "Computed completion" }
                        "Source diffs, compiler checks, deployment, and live silicon readback remain distinct evidence gates."
                    }
                    p {
                        strong { "Human control" }
                        "Spending, residency, consent, shutdown, and final merge approval stay explicitly with the human operator."
                    }
                }
                p class="atlas-honesty" {
                    "Current source implements the linked six-stage turn pipeline, separate JSONL ledgers, model identity router, session boundaries, sealed state engines, and work-harness controls documented here."
                }
            }

            section class="atlas-symphony-bridge atlas-aegis-bridge" aria-labelledby="aegis-bridge-heading" {
                p class="portrait-index" { "Defensive extension" }
                div {
                    h2 id="aegis-bridge-heading" { "AEGIS puts Atlas on the defender's side of the door." }
                    p {
                        "Extending Atlas into an on-prem defender that reads estate signals, contains intrusions inside authorized boundaries, and preserves forensic evidence. Passed 59 of 62 checks (95.2%) in its August 20, 2026 frozen evaluation."
                    }
                    a class="portrait-inline-link" href="/aegis" { "See the AEGIS project and evaluation record" }
                }
            }

            section class="atlas-symphony-bridge" aria-labelledby="symphony-bridge-heading" {
                p class="portrait-index" { "How the work gets done" }
                div {
                    h2 id="symphony-bridge-heading" { "Symphony coordinates multi-model execution at scale." }
                    p {
                        "Missions enter bounded queues, execute in disjoint worktrees across Codex, Claude, and Grok, pass independent L2 review, and close only after evidence gates clear."
                    }
                    a class="portrait-inline-link" href="/symphony" { "See the documented Symphony process" }
                }
            }

            section class="soul-closing atlas-closing" {
                p class="portrait-index" { "What it means" }
                blockquote { "Atlas is the strongest system I have built so far." }
                p {
                    "It carries the love, grief, discipline, and curiosity that shaped me, alongside an evidence ledger anyone can inspect."
                }
                div class="portrait-actions" {
                    a class="portrait-link" href="/evidence" { "Inspect verification receipts" }
                    a class="portrait-link quiet" href="/software" { "Explore software practice" }
                    a class="portrait-link quiet" href="/path" { "Read career path" }
                }
            }
        }
    }
}
