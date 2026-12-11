use maud::{html, Markup};
use crate::pages::data::{
    SYMPHONY_FIRST_ACTORS, SYMPHONY_FIRST_LANES, SYMPHONY_PHASES, SYMPHONY_TRACKS,
};

const INVOCATION_TEXT: &str = "Act as the orchestrator of models. Choose the GPT model and thinking level each task requires. Save time and tokens by matching capability to the work. Continue through completion. Use subagents in multiple chats that can work at the same time. Start an independent gatekeeper to preserve the lane boundaries. Act as the executive director and conductor. Your name is Atlas. Welcome to Earth. Please proceed with our Symphony. I'll see you on the other side, brother.";
const ATLAS_OPENING_TEXT: &str = "Atlas online. I'm splitting the Symphony by risk and cost...";

struct VersionEntry {
    id: &'static str,
    date: &'static str,
    name: &'static str,
    blurb: &'static str,
}

const SYMPHONY_VERSIONS: &[VersionEntry] = &[
    VersionEntry {
        id: "v1.0",
        date: "30 Jul 2026",
        name: "Star Topology",
        blurb: "Atlas coordinated five isolated first-level lanes for gatekeeping, recovery, publishing, backup, and capability artifacts from a single hub.",
    },
    VersionEntry {
        id: "v2.0",
        date: "30 Jul 2026",
        name: "Operating Desk",
        blurb: "Added a binding operating contract and delivery ledger so source edits, merges, deployment, and live proof stayed separate stages.",
    },
    VersionEntry {
        id: "v3.0 / 3.1",
        date: "late Jul 2026",
        name: "Two-Tier Process",
        blurb: "Introduced dedicated lead and leaf roles, cost-aware model selection, and strict isolation boundaries between concurrent work lanes.",
    },
    VersionEntry {
        id: "v4.0",
        date: "Aug 2026",
        name: "Hive Face",
        blurb: "Formalized four lead roles, bounded node fan-out to three children per lead, and separated lateral status signals from command authority.",
    },
    VersionEntry {
        id: "Current L-tier",
        date: "13 Aug 2026",
        name: "Conductor, Stewards, and Focused Cells",
        blurb: "L1 coordinates the assignment, L2 stewards separate architecture, independent review, evidence, and operations, and L3 cells execute narrow edits, tests, and receipts.",
    },
];

struct MapBlock {
    x: u32,
    y: u32,
    w: u32,
    title: &'static str,
    line_a: &'static str,
    line_b: Option<&'static str>,
    stroke: &'static str,
    dashed: bool,
}

const MAP_BLOCKS: &[MapBlock] = &[
    MapBlock {
        x: 150,
        y: 80,
        w: 230,
        title: "4k standing prompt",
        line_a: "typed ~169x",
        line_b: Some("MobDev + Panel already exist"),
        stroke: "#9b819f",
        dashed: false,
    },
    MapBlock {
        x: 390,
        y: 80,
        w: 160,
        title: "codeharness",
        line_a: "25 Jul: four primitives",
        line_b: Some("model proposes, harness disposes"),
        stroke: "#7fb8a6",
        dashed: false,
    },
    MapBlock {
        x: 560,
        y: 80,
        w: 150,
        title: "rename -> Atlas",
        line_a: "26-27 Jul sole home",
        line_b: Some("codeharness name retires"),
        stroke: "#9b819f",
        dashed: false,
    },
    MapBlock {
        x: 720,
        y: 80,
        w: 170,
        title: "desktop + remote",
        line_a: "Gate A 1 Aug closed",
        line_b: Some("board :4319"),
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 900,
        y: 80,
        w: 230,
        title: "Boston atlas CLI",
        line_a: "10 Aug front door",
        line_b: Some("separate July Tauri desk"),
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 300,
        y: 194,
        w: 130,
        title: "HiveMind",
        line_a: "21 Jul: DHG word hive",
        line_b: None,
        stroke: "#9b819f",
        dashed: false,
    },
    MapBlock {
        x: 440,
        y: 194,
        w: 150,
        title: "Documents/Atlas",
        line_a: "28 Jul counterpart bible",
        line_b: None,
        stroke: "#7fb8a6",
        dashed: false,
    },
    MapBlock {
        x: 600,
        y: 194,
        w: 200,
        title: "Four homes",
        line_a: "Mac, Pi, Boston, Queen",
        line_b: None,
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 810,
        y: 194,
        w: 150,
        title: "Intent sealed",
        line_a: "4 Aug: two drives",
        line_b: None,
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 500,
        y: 308,
        w: 160,
        title: "Symphony 3.0 -> 4.0",
        line_a: "planners + draft",
        line_b: None,
        stroke: "#9b819f",
        dashed: false,
    },
    MapBlock {
        x: 680,
        y: 308,
        w: 200,
        title: "Boston hive boots",
        line_a: "9-10 Aug A -> H/B/F",
        line_b: None,
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 890,
        y: 308,
        w: 130,
        title: "Darwin organs",
        line_a: "DNA, kill, breed",
        line_b: None,
        stroke: "#d3a85b",
        dashed: false,
    },
    MapBlock {
        x: 1030,
        y: 308,
        w: 100,
        title: "Pop 815",
        line_a: "max 40 active",
        line_b: None,
        stroke: "#d7755d",
        dashed: true,
    },
    MapBlock {
        x: 860,
        y: 416,
        w: 160,
        title: "Isolated law",
        line_a: "12 Aug + Gate B",
        line_b: None,
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 1030,
        y: 416,
        w: 100,
        title: "L2 factory",
        line_a: "13 Aug staged",
        line_b: None,
        stroke: "#d3a85b",
        dashed: true,
    },
    MapBlock {
        x: 850,
        y: 526,
        w: 150,
        title: "Image GPU",
        line_a: "stoppable 4090",
        line_b: None,
        stroke: "#8eac78",
        dashed: false,
    },
    MapBlock {
        x: 1010,
        y: 526,
        w: 120,
        title: "Video path",
        line_a: "installed, 0 clips",
        line_b: None,
        stroke: "#d3a85b",
        dashed: true,
    },
    MapBlock {
        x: 390,
        y: 640,
        w: 180,
        title: "GitHub history",
        line_a: "25 Jul - 1 Aug record",
        line_b: None,
        stroke: "#d7755d",
        dashed: true,
    },
    MapBlock {
        x: 590,
        y: 640,
        w: 200,
        title: "Forgejo save plane",
        line_a: "Mac origin, PR #11",
        line_b: None,
        stroke: "#7fb8a6",
        dashed: false,
    },
    MapBlock {
        x: 810,
        y: 640,
        w: 160,
        title: "Boston factory",
        line_a: "7-commit bootstrap",
        line_b: None,
        stroke: "#d3a85b",
        dashed: false,
    },
];

fn render_symphony_chapter_nav(active: &str) -> Markup {
    let chapters = [
        ("overview", "/symphony", "Overview: Symphony Doctrine"),
        ("first", "/symphony/first", "First Run: July 30 Sovereign Forge"),
        ("workflow", "/symphony/workflow", "Workflow: L1/L2/L3 & Cycle Phases"),
        ("map", "/symphony/map", "Map: Six-Track Timeline (Jun - Aug 2026)"),
    ];
    html! {
        nav class="subpage-nav" aria-label="Symphony chapters" style="margin-top: 56px; border-top: 1px solid var(--line); padding-top: 28px;" {
            p class="eyebrow" { "SYMPHONY CHAPTERS" }
            div class="grid2" style="margin-top: 14px;" {
                @for (id, href, label) in chapters {
                    a href=(href) class=(if id == active { "card active" } else { "card" }) style="display: block;" {
                        p class="meta" { @if id == active { "CURRENT CHAPTER" } @else { "READ CHAPTER" } }
                        h3 style="font-size: 20px;" { (label) }
                    }
                }
            }
            p class="note" style="margin-top: 18px;" {
                "Related reading: "
                a href="/atlas" { "Atlas architecture" }
                " · "
                a href="/works/atlas-symphony" { "Atlas Symphony work dossier" }
                " · "
                a href="/works/atlas-harness" { "Atlas Harness" }
                " · "
                a href="/evidence" { "Evidence ledger" }
            }
        }
    }
}

fn render_first_run_svg() -> Markup {
    let nodes: &[(&str, u32, u32, u32, u32, &str, &str, &str, &str)] = &[
        ("drake", 430, 16, 200, 54, "Drake Stapleton", "inventor · final approval", "#2b2233", "#9b819f"),
        ("instance", 370, 108, 320, 56, "Sovereign Forge Instance", "Atlas orchestrator · named 30 Jul 2026", "#24202c", "#7fb8a6"),
        ("gk", 24, 232, 190, 52, "Gatekeeper", "preserves lane boundaries", "#27212f", "#9b819f"),
        ("rec", 232, 232, 190, 52, "Recovery", "storage & credentials", "#321b22", "#d7755d"),
        ("pub", 440, 232, 190, 52, "Publisher", "contained deployment", "#27212f", "#8eac78"),
        ("dr", 648, 232, 190, 52, "Backup / DR", "isolated recovery check", "#27212f", "#7fb8a6"),
        ("cap", 856, 232, 190, 52, "Capability / Artifacts", "tools & packaging", "#27212f", "#7fb8a6"),
        ("codex", 80, 344, 280, 54, "Codex · ChatGPT desktop", "first runtime · thread 019fb4ec (16:27Z)", "#1d1824", "#8eac78"),
        ("claude", 395, 344, 280, 54, "Claude · Independent catalog", "behavior & harness requirements", "#1d1824", "#9b819f"),
        ("grok", 710, 344, 280, 54, "Grok · Live observer", "16:40Z observation record", "#1d1824", "#9b819f"),
    ];

    html! {
        svg
            viewBox="0 0 1070 424"
            role="img"
            aria-label="First Atlas Symphony star-topology diagram: Drake Stapleton invokes Sovereign Forge Atlas instance, branching to five bounded lanes and Codex, Claude, and Grok runtimes"
            style="max-width: 100%; height: auto; display: block;"
        {
            defs {
                marker id="sym-arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#9b819f" {}
                }
            }
            // Command link: Drake -> Instance
            line x1="530" y1="70" x2="530" y2="108" stroke="#9b819f" stroke-width="1.8" marker-end="url(#sym-arr)" {}
            // Star fan-out: Instance -> 5 Initial Lanes
            line x1="470" y1="164" x2="119" y2="232" stroke="#7fb8a6" stroke-width="1.6" marker-end="url(#sym-arr)" {}
            line x1="500" y1="164" x2="327" y2="232" stroke="#d7755d" stroke-width="1.6" marker-end="url(#sym-arr)" {}
            line x1="530" y1="164" x2="535" y2="232" stroke="#8eac78" stroke-width="1.6" marker-end="url(#sym-arr)" {}
            line x1="560" y1="164" x2="743" y2="232" stroke="#7fb8a6" stroke-width="1.6" marker-end="url(#sym-arr)" {}
            line x1="590" y1="164" x2="951" y2="232" stroke="#7fb8a6" stroke-width="1.6" marker-end="url(#sym-arr)" {}
            // Independent runtime and reviewer links
            line x1="220" y1="284" x2="220" y2="344" stroke="#8eac78" stroke-width="1.5" stroke-dasharray="5 4" {}
            line x1="535" y1="284" x2="535" y2="344" stroke="#b8aab9" stroke-width="1.5" stroke-dasharray="5 4" {}
            line x1="850" y1="284" x2="850" y2="344" stroke="#b8aab9" stroke-width="1.5" stroke-dasharray="5 4" {}

            @for (_, x, y, w, h, title, sub, fill, stroke) in nodes {
                g {
                    rect x=(x) y=(y) width=(w) height=(h) rx="12" fill=(fill) stroke=(stroke) stroke-width="1.8" {}
                    text x=(x + w / 2) y=(y + 22) text-anchor="middle" fill="#fff8ee" font-size="13" font-weight="700" { (title) }
                    text x=(x + w / 2) y=(y + 39) text-anchor="middle" fill="#ded3df" font-size="10.5" { (sub) }
                }
            }
        }
    }
}

fn render_command_tree_svg() -> Markup {
    let boxes: &[(u32, u32, u32, u32, &str, &str, &str)] = &[
        (445, 22, 290, 62, "Michael Drake Stapleton", "purpose · limits · final approval", "#f5b041"),
        (420, 126, 340, 68, "L1 · Conductor", "scope · sequence · authority · synthesis", "#e08b4f"),
        (55, 242, 250, 62, "L2 · Architecture", "design and implementation steward", "#f5b041"),
        (325, 242, 250, 62, "L2 · Independent Review", "challenge · verify · approve", "#6ec69b"),
        (595, 242, 250, 62, "L2 · Evidence", "tests · hashes · sources · verdict", "#6ec69b"),
        (865, 242, 250, 62, "L2 · Operations", "provider state · cost · teardown", "#fbbf24"),
        (55, 382, 240, 66, "L3 · Build Cells", "focused edits · unit tests", "#f5b041"),
        (330, 382, 240, 66, "L3 · Review Cells", "threats · mismatch · falsifiers", "#6ec69b"),
        (610, 382, 240, 66, "L3 · Proof Cells", "manifests · receipts · readback", "#6ec69b"),
        (885, 382, 240, 66, "L3 · Provider Cells", "inventory · lifecycle · cleanup", "#fbbf24"),
    ];

    html! {
        svg
            viewBox="0 0 1180 518"
            role="img"
            aria-label="Atlas Symphony L1, L2, and L3 command tree showing Michael Drake Stapleton human authority, L1 Conductor, four L2 stewards, and four L3 execution cell groups"
            style="max-width: 100%; height: auto; display: block;"
        {
            defs {
                marker id="cmd-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#f5b041" {}
                }
                marker id="cmd-review" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#6ec69b" {}
                }
            }
            text class="svg-diagram-accent" x="24" y="54" fill="#f5b041" font-size="11" font-weight="700" letter-spacing="1.5" { "HUMAN" }
            text class="svg-diagram-accent" x="24" y="164" fill="#e08b4f" font-size="11" font-weight="700" letter-spacing="1.5" { "L1" }
            text class="svg-diagram-accent" x="24" y="276" fill="#f5b041" font-size="11" font-weight="700" letter-spacing="1.5" { "L2" }
            text class="svg-diagram-accent" x="24" y="418" fill="#6ec69b" font-size="11" font-weight="700" letter-spacing="1.5" { "L3" }

            line x1="590" y1="84" x2="590" y2="126" stroke="#f5b041" stroke-width="2" marker-end="url(#cmd-arrow)" {}
            line x1="590" y1="194" x2="590" y2="232" stroke="#f5b041" stroke-width="2" marker-end="url(#cmd-arrow)" {}
            path d="M 590 212 H 180 V 242 M 590 212 H 450 V 242 M 590 212 H 720 V 242 M 590 212 H 990 V 242" fill="none" stroke="#f5b041" stroke-width="1.8" {}
            line x1="175" y1="304" x2="175" y2="382" stroke="#f5b041" stroke-width="1.8" marker-end="url(#cmd-arrow)" {}
            line x1="450" y1="304" x2="450" y2="382" stroke="#6ec69b" stroke-width="1.8" marker-end="url(#cmd-review)" {}
            line x1="730" y1="304" x2="730" y2="382" stroke="#6ec69b" stroke-width="1.8" marker-end="url(#cmd-review)" {}
            line x1="1005" y1="304" x2="1005" y2="382" stroke="#f5b041" stroke-width="1.8" marker-end="url(#cmd-arrow)" {}

            path d="M 450 304 C 450 336 720 336 720 304" fill="none" stroke="#6ec69b" stroke-width="1.8" stroke-dasharray="6 5" marker-end="url(#cmd-review)" {}
            text class="svg-diagram-accent" x="585" y="348" text-anchor="middle" fill="#6ec69b" font-size="11" font-weight="700" { "INDEPENDENT REVIEW CLEARS IMPLEMENTATION" }

            @for (x, y, w, h, title, sub, accent) in boxes {
                g {
                    rect x=(x) y=(y) width=(w) height=(h) rx="6" fill="#171d2c" stroke=(accent) stroke-width="1.8" {}
                    rect x=(x) y=(y) width="6" height=(h) rx="2" fill=(accent) {}
                    text x=(x + w / 2 + 3) y=(y + 24) text-anchor="middle" fill="#f6f0e4" font-size="14" font-weight="700" { (title) }
                    text x=(x + w / 2 + 3) y=(y + 44) text-anchor="middle" fill="#d5cbb8" font-size="11" { (sub) }
                }
            }

            path d="M 175 448 V 480 H 1005 V 448" fill="none" stroke="#f5b041" stroke-width="1.6" {}
            text class="svg-diagram-note" x="590" y="502" text-anchor="middle" fill="#d5cbb8" font-size="12" font-weight="700" { "L3 RECEIPTS -> L2 VERDICTS -> L1 SYNTHESIS -> HUMAN GO WHEN REQUIRED" }
        }
    }
}

fn cycle_scope_lines(id: &str, fallback: &'static str) -> (&'static str, &'static str) {
    match id {
        "admit" => ("Bind scope, cost,", "and authority"),
        "conduct" => ("Reuse prior work", "and sequence"),
        "separate" => ("Independent L2", "stewards & review"),
        "execute" => ("Focused L3 cells:", "edits, tests, receipts"),
        "verify" => ("Exact candidate", "proof & teardown"),
        "close" => ("L2 verdicts, L1", "synthesis, human GO"),
        _ => (fallback, ""),
    }
}

fn render_cycle_overview_svg() -> Markup {
    html! {
        svg
            viewBox="0 0 1200 210"
            role="img"
            aria-label="Six-phase Atlas Symphony operator dispatch cycle from Admit through Close"
            style="max-width: 100%; height: auto; display: block;"
        {
            @for (idx, phase) in SYMPHONY_PHASES.iter().enumerate() {
                @let x = 12 + (idx as u32) * 198;
                @let accent = if idx % 2 == 0 { "#f5b041" } else { "#e08b4f" };
                @let (line1, line2) = cycle_scope_lines(phase.id, phase.scope);
                g {
                    rect x=(x) y="24" width="182" height="140" rx="6" fill="#171d2c" stroke=(accent) stroke-width="1.8" {}
                    rect x=(x) y="24" width="182" height="6" fill=(accent) {}
                    text x=(x + 14) y="56" fill=(accent) font-size="11" font-weight="700" letter-spacing="1.4" { (phase.step) }
                    text x=(x + 14) y="84" fill="#f6f0e4" font-size="16" font-weight="700" { (phase.title) }
                    text x=(x + 14) y="110" fill="#d5cbb8" font-size="11" { (line1) }
                    @if !line2.is_empty() {
                        text x=(x + 14) y="128" fill="#d5cbb8" font-size="11" { (line2) }
                    }
                }
                @if idx < SYMPHONY_PHASES.len() - 1 {
                    line x1=(x + 182) y1="94" x2=(x + 198) y2="94" stroke="#f5b041" stroke-width="2" {}
                }
            }
            text class="svg-diagram-note" x="600" y="192" text-anchor="middle" fill="#d5cbb8" font-size="12" {
                "Each gate preserves evidence and returns the verified state to the next focused attempt."
            }
        }
    }
}

fn render_birdseye_svg() -> Markup {
    let axis_dates = [
        "18 Jun", "21 Jul", "25 Jul", "27 Jul", "1 Aug", "7-8 Aug", "9-10 Aug", "11-13 Aug",
    ];
    let track_labels: &[(u32, &str)] = &[
        (114, "1 · Harness"),
        (228, "2 · Counterpart"),
        (342, "3 · Hive"),
        (450, "4 · Isolated law"),
        (560, "5 · Image / video"),
        (674, "6 · Where bits live"),
    ];

    html! {
        svg
            viewBox="0 0 1180 740"
            role="img"
            aria-label="Six-track Bird's-Eye orchestration timeline spanning June 18 to August 13, 2026 across Harness, Counterpart, Hive, Isolated law, Image and video, and Where bits live"
            style="max-width: 100%; height: auto; display: block;"
        {
            line x1="150" y1="38" x2="1140" y2="38" stroke="rgba(155,129,159,0.45)" stroke-width="1.5" {}
            @for (idx, label) in axis_dates.iter().enumerate() {
                @let x = 160 + (idx as u32) * 130;
                text class="birdseye-axis" x=(x) y="28" font-size="11" font-weight="700" { (label) }
                line x1=(x) y1="38" x2=(x) y2="716" stroke="rgba(155,129,159,0.14)" stroke-dasharray="3 4" {}
            }
            @for (y, label) in track_labels {
                text class="birdseye-axis" x="14" y=(y) font-size="12" font-weight="700" { (label) }
            }
            @for block in MAP_BLOCKS {
                @let height = if block.line_b.is_some() { 64 } else { 56 };
                g {
                    @if block.dashed {
                        rect x=(block.x) y=(block.y) width=(block.w) height=(height) rx="10" fill="#24202c" stroke=(block.stroke) stroke-width="1.6" stroke-dasharray="4 3" {}
                    } @else {
                        rect x=(block.x) y=(block.y) width=(block.w) height=(height) rx="10" fill="#24202c" stroke=(block.stroke) stroke-width="1.6" {}
                    }
                    text x=(block.x + 12) y=(block.y + 22) fill="#fff8ee" font-size="12" font-weight="700" { (block.title) }
                    text x=(block.x + 12) y=(block.y + 39) fill="#ded3df" font-size="10.5" { (block.line_a) }
                    @if let Some(line_b) = block.line_b {
                        text x=(block.x + 12) y=(block.y + 54) fill="#bca9c2" font-size="10" { (line_b) }
                    }
                }
            }
        }
    }
}

fn render_overview_page() -> Markup {
    html! {
        div class="wrap" {
            p class="kicker" { "PUBLIC RECORD · FIRST RUN 30 JULY 2026" }
            h1 {
                "Atlas "
                em { "Symphony" }
            }
            p class="lede" {
                "Atlas Symphony is a gated process for coordinating multiple AI models on one mission. I designed, named, and first ran it on 30 July 2026."
            }
            p class="law" {
                "A Symphony splits work into bounded lanes, pairs execution with independent review, matches model capability to task risk and cost, and keeps final approval with the human operator."
            }

            div class="metrics" {
                div class="metric" {
                    b { "Drake Stapleton" }
                    span { "Designer, first operator, and final approval authority." }
                }
                div class="metric" {
                    b { "30 Jul 2026" }
                    span { "First documented run, for Sovereign Forge live operations." }
                }
                div class="metric" {
                    b { "L1 / L2 / L3" }
                    span { "Three-tier command hierarchy separating conductor, stewards, and cells." }
                }
                div class="metric" {
                    b { "6 Phases" }
                    span { "Ordered lifecycle from Admit through Verify and human Close." }
                }
            }

            h2 class="sec" { "L1 / L2 / L3 Command Architecture" }
            div class="grid3" {
                article class="card" {
                    p class="kind" { "TIER L1 · CONDUCTOR" }
                    h3 { "Mission Sequencing" }
                    p { "Admits the mission, defines write boundaries and cost budgets, reuses verified prior artifacts, and synthesizes final outcomes before asking the human operator for GO." }
                }
                article class="card" {
                    p class="kind" { "TIER L2 · STEWARDS" }
                    h3 { "Separated Authority" }
                    p { "Splits Architecture, Independent Review, Evidence, and Operations into distinct stewards so no single model lane writes and approves the same diff." }
                }
                article class="card" {
                    p class="kind" { "TIER L3 · EXECUTION CELLS" }
                    h3 { "Scoped Proof & Edits" }
                    p { "Executes narrow file edits, unit tests, threat probes, cryptographic receipts, and provider teardown inside disjoint worktrees." }
                }
            }

            h2 class="sec" { "The Public Invocation" }
            blockquote class="invoke" {
                (INVOCATION_TEXT)
                cite { "Drake Stapleton · 30 July 2026 · Sovereign Forge live-ops · Atlas opening: \"" (ATLAS_OPENING_TEXT) "\"" }
            }

            h2 class="sec" { "Mission Lifecycle" }
            div class="grid3" {
                @for phase in SYMPHONY_PHASES {
                    article class="card" {
                        p class="kind" { "PHASE " (phase.step) }
                        h3 { (phase.title) }
                        p class="meta" { (phase.scope) }
                        p { (phase.detail) }
                    }
                }
            }

            h2 class="sec" { "Versions of the Process" }
            div class="grid2" {
                @for version in SYMPHONY_VERSIONS {
                    article class="card" {
                        p class="meta" { (version.id) " · " (version.date) }
                        h3 { (version.name) }
                        p { (version.blurb) }
                    }
                }
            }

            h2 class="sec" { "Cite This Record" }
            div class="citebox" {
                "Stapleton, Michael Drake. "
                i { "Atlas Symphony" }
                ". First run 30 July 2026 (Sovereign Forge live-ops). "
                a href="/symphony" { "https://www.drakestapleton.com/symphony" }
            }

            (render_symphony_chapter_nav("overview"))
        }
    }
}

fn render_first_page() -> Markup {
    html! {
        div class="wrap" {
            p class="kicker" { "FIRST NAMED INSTANCE · SOVEREIGN FORGE LIVE-OPS · 30 JULY 2026" }
            h1 { "The First Documented Run" }
            p class="lede" {
                "I wrote the invocation, named the orchestrator Atlas, and authorized the run on July 30, 2026. Michael Drake Stapleton is the inventor and final approver; Codex, Claude, and Grok served as runtime, cataloger, and live observer."
            }

            h2 class="sec" { "The Public Invocation" }
            blockquote class="invoke" {
                (INVOCATION_TEXT)
                cite { "Drake Stapleton · 30 July 2026 · prior turn: \"What's left in our development plan?\"" }
            }
            p class="law" {
                "Atlas opening in role: \"" (ATLAS_OPENING_TEXT) "\""
            }

            h2 class="sec" { "Star-Topology First Run Diagram" }
            div class="card diagram-card" {
                (render_first_run_svg())
                p class="note" style="margin-top: 14px;" {
                    "Solid arrows mark command and lane fan-out from Drake through Sovereign Forge Atlas to five bounded lanes. Dashed lines show runtime hosting (Codex) and independent observation (Claude and Grok)."
                }
            }

            h2 class="sec" { "Actor Roster" }
            div class="card roster-table-card table-scroll" {
                table {
                    thead {
                        tr {
                            th { "Started" }
                            th { "Name" }
                            th { "Role" }
                            th { "Kind" }
                        }
                    }
                    tbody {
                        @for actor in SYMPHONY_FIRST_ACTORS {
                            tr {
                                td { (actor.started) }
                                td { (actor.name) }
                                td { (actor.role) }
                                td { (actor.kind) }
                            }
                        }
                    }
                }
            }

            div class="grid2" style="margin-top: 16px;" {
                @for actor in SYMPHONY_FIRST_ACTORS {
                    article class="case" {
                        p class="kind" { (actor.kind) " · " (actor.started) }
                        h3 { (actor.name) }
                        p class="meta" { (actor.role) }
                        p { (actor.note) }
                    }
                }
            }

            h2 class="sec" { "Five Initial Lanes" }
            div class="grid2" {
                @for lane in SYMPHONY_FIRST_LANES {
                    article class="card" {
                        h3 { (lane.name) }
                        p { (lane.job) }
                    }
                }
            }
            p class="note" style="margin-top: 14px;" {
                "Lane nicknames recorded in the first execution log: Popper · Lagrange · Avicenna · Plato · Jason · Hypatia."
            }

            (render_symphony_chapter_nav("first"))
        }
    }
}

fn render_workflow_page() -> Markup {
    html! {
        div class="wrap wide" {
            p class="kicker" { "SYSTEM WORKFLOW · L1 / L2 / L3 COMMAND TREE · CYCLE PHASES" }
            h1 { "AI Orchestration Workflow" }
            p class="lede" {
                "The Boston Atlas workflow separates command into three levels. L1 coordinates the full assignment, L2 separates architecture, independent review, evidence, and operations, and L3 executes focused edits, tests, provider probes, and cryptographic receipts."
            }

            h2 class="sec" { "Command Tree: Who Talks to Whom" }
            div class="card" {
                (render_command_tree_svg())
            }

            h2 class="sec" { "Cycle Sequence Overview" }
            div class="card" {
                (render_cycle_overview_svg())
            }

            h2 class="sec" { "Interactive Operator Cycle Explorer" }
            p class="note" {
                "Select any of the six operator phases below to inspect its scope, authority boundary, and verification rule."
            }
            div class="practice-chart-controls" role="group" aria-label="Symphony workflow phases" style="margin-top: 18px; margin-bottom: 20px;" {
                @for (idx, phase) in SYMPHONY_PHASES.iter().enumerate() {
                    @let is_first = idx == 0;
                    button
                        type="button"
                        class=(if is_first { "active" } else { "" })
                        data-phase-select=(phase.id)
                        aria-pressed=(if is_first { "true" } else { "false" })
                        style="min-height: 44px;"
                    {
                        (phase.step) " · " (phase.title)
                    }
                }
            }

            div class="workflow-phase-panels" {
                @for (idx, phase) in SYMPHONY_PHASES.iter().enumerate() {
                    @let is_first = idx == 0;
                    article
                        class=(if is_first { "card active" } else { "card" })
                        data-phase-panel=(phase.id)
                        hidden[!is_first]
                    {
                        p class="kind" { "PHASE " (phase.step) " · " (phase.scope) }
                        h3 { (phase.title) }
                        p { (phase.detail) }
                    }
                }
            }

            (render_symphony_chapter_nav("workflow"))
        }
    }
}

fn render_map_page() -> Markup {
    html! {
        div class="wrap wide map-page" {
            p class="kicker" { "ARCHITECTURE MAP · 18 JUN TO 13 AUG 2026" }
            h1 { "Bird's-Eye Orchestration Map" }
            p class="lede" {
                "This six-track timeline traces concurrent Atlas development and multi-model orchestration from June 18 through August 13, 2026, from standing prompts to isolated L2 factories and Forgejo persistence."
            }

            h2 class="sec" { "Six-Track Timeline (18 Jun to 13 Aug 2026)" }
            div class="card" {
                (render_birdseye_svg())
            }

            h2 class="sec" { "Inspect Track Milestones" }
            div class="practice-chart-controls" role="group" aria-label="Filter orchestration tracks" style="margin-top: 18px; margin-bottom: 20px;" {
                button
                    type="button"
                    class="active"
                    data-track-select="all"
                    aria-pressed="true"
                    style="min-height: 44px;"
                {
                    "All 6 Tracks"
                }
                @for track in SYMPHONY_TRACKS {
                    button
                        type="button"
                        data-track-select=(track.id)
                        aria-pressed="false"
                        style="min-height: 44px;"
                    {
                        (track.title)
                    }
                }
            }

            div class="grid2" {
                @for track in SYMPHONY_TRACKS {
                    article class="card" data-track-panel=(track.id) {
                        p class="kind" { (track.span) }
                        h3 { (track.title) }
                        p class="meta" { (track.milestones) }
                        p { (track.summary) }
                    }
                }
            }

            (render_symphony_chapter_nav("map"))
        }
    }
}

pub fn render_symphony_page(subpage: Option<&str>) -> Markup {
    match subpage {
        Some("first") => render_first_page(),
        Some("workflow") => render_workflow_page(),
        Some("map") => render_map_page(),
        _ => render_overview_page(),
    }
}
