use maud::{html, Markup};
use crate::components::voicemark::render_his_words;
use crate::pages::data::{AI_WORKSPACES, PRACTICE_TIMELINE, PracticePoint, TOKEN_LAYERS};

struct StackGroup {
    eyebrow: &'static str,
    title: &'static str,
    body: &'static str,
    tools: &'static [&'static str],
    proof: &'static str,
}

const WORKING_STACK: &[StackGroup] = &[
    StackGroup {
        eyebrow: "Daily surface",
        title: "Ghostty, Chrome, and terminal-first work",
        body: "I use Ghostty for SSH, Git, coding models, model serving, and training logs. I use Chrome for product testing, local previews, provider consoles, and research.",
        tools: &["Ghostty", "Chrome", "Git", "GitHub CLI", "SSH"],
        proof: "I move through this surface every day across Atlas, GPU clusters, and the portfolio.",
    },
    StackGroup {
        eyebrow: "Languages",
        title: "Rust, TypeScript, and Python in active rotation",
        body: "I use Rust for compiled inference engines, low-RSS daemons, and static rendering. I use TypeScript and Python for product interfaces, operator desks, evaluations, and automation, supported by SQL, HTML, CSS, and shell.",
        tools: &["Rust", "TypeScript", "Python", "SQL", "HTML/CSS", "Shell"],
        proof: "I use these languages across AIEN, Atlas Harness, MobHub, BeltBrain, and this site.",
    },
    StackGroup {
        eyebrow: "Product software",
        title: "Full-stack interfaces, ledgers, and workflows",
        body: "I build responsive product surfaces, server routes, data models, background jobs, and permission-aware workflows backed by Postgres, storage, and realtime product state.",
        tools: &["Axum", "Maud", "Node.js", "Postgres", "Supabase", "Clerk"],
        proof: "I use this stack for community operations, planning, ledgers, research, and AI-assisted workflows.",
    },
    StackGroup {
        eyebrow: "Delivery",
        title: "Git history is part of the product",
        body: "I use branches, isolated worktrees, pull requests, reviews, migrations, deployment receipts, and live checks to carry a change from idea to operating software.",
        tools: &["Git", "GitHub", "Forgejo", "Docker", "Linux", "CI"],
        proof: "I have preserved 4,701 unique commits across 94 project trees.",
    },
    StackGroup {
        eyebrow: "Models and compute",
        title: "Training, serving, and evaluation",
        body: "I work across hosted models, local models, adapters, quantization, GPU services, sealed evaluations, and multi-provider review on DGX Spark GB10 and remote GPU clusters.",
        tools: &["DGX Spark GB10", "Hugging Face", "PEFT", "vLLM", "OpenRouter", "Ollama"],
        proof: "I have trained adapters, operated private inference and live model services, run evaluations, and recovered failed systems.",
    },
    StackGroup {
        eyebrow: "Interfaces",
        title: "Discord, Raspberry Pi, and real communities",
        body: "I use Discord as a permanent front door for Atlas and community systems. I connect Raspberry Pi services, APIs, databases, and browser products so people can use the work directly.",
        tools: &["Discord APIs", "Raspberry Pi", "REST APIs", "Webhooks", "Browser UI"],
        proof: "I use these interfaces across Atlas, Guild operations, MobHub, MobPay, and community automation.",
    },
];

struct PracticeMethod {
    title: &'static str,
    body: &'static str,
}

const PRACTICE_METHODS: &[PracticeMethod] = &[
    PracticeMethod {
        title: "Source lines present",
        body: "An August 13, 2026 census counted 4.97M first-party source lines across six curated workstation roots.",
    },
    PracticeMethod {
        title: "Lines added and commits",
        body: "The 70-week Git timeline covers 94 own trees, deduplicates commit SHAs, and sums text additions from April 14, 2025 through August 13, 2026.",
    },
    PracticeMethod {
        title: "Retained conversation text",
        body: "The 32.1M measure estimates unique human and assistant message text at four characters per token across preserved session exports.",
    },
    PracticeMethod {
        title: "Product AI I/O (79.9M total)",
        body: "MobHub recorded 47.8M input and output tokens across 4,895 product calls. Adding this measured surface to 32.1M retained conversation text yields 79.9M documented AI I/O tokens.",
    },
    PracticeMethod {
        title: "Coding-agent processing",
        body: "Native coding-agent usage totals 76.6B tokens. Context replay, cache reads, tools, and subagents dominate that measure, so it is reported separately as computational volume.",
    },
    PracticeMethod {
        title: "Early-story evidence",
        body: "Sixteen reconstructed notes preserve dated ChatGPT titles and themes from February 5, 2023 onward. Work records establish Six Sigma and manufacturing chronology.",
    },
    PracticeMethod {
        title: "Windsurf evidence",
        body: "Forty paid receipts, 32 pairing records, project trees, and a rules file establish Windsurf use from April 2025 through May 2026.",
    },
    PracticeMethod {
        title: "Source archive",
        body: "The archive contains detailed Claude Code (760 sessions), Codex (1,380 threads), and Grok Build (1,461 sessions) transcripts alongside 16 reconstructed ChatGPT notes.",
    },
];

#[derive(Clone, Copy)]
enum TimelineMetric {
    Lines,
    Commits,
    Tokens,
}

impl TimelineMetric {
    fn key(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "lines",
            TimelineMetric::Commits => "commits",
            TimelineMetric::Tokens => "tokens",
        }
    }

    fn button_label(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "Lines added",
            TimelineMetric::Commits => "Commits",
            TimelineMetric::Tokens => "AI conversation",
        }
    }

    fn title(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "Weekly source lines added",
            TimelineMetric::Commits => "Weekly unique commits",
            TimelineMetric::Tokens => "Weekly retained AI conversation tokens",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "Text additions across 94 SHA-deduped project trees (70-week Git timeline)",
            TimelineMetric::Commits => "Distinct commit SHAs across the same 94 project trees (70-week Git timeline)",
            TimelineMetric::Tokens => "Human and assistant message text from dense transcript exports (8 active weeks in timeline)",
        }
    }

    fn total_label(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "source lines added in timeline",
            TimelineMetric::Commits => "commits in timeline (4,701 total across 94 trees)",
            TimelineMetric::Tokens => "dense-window conversation tokens (32.1M retained overall)",
        }
    }

    fn source(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "SHA-deduped Git history (94 trees)",
            TimelineMetric::Commits => "SHA-deduped Git history (94 trees)",
            TimelineMetric::Tokens => "Claude Code, Codex, and Grok Build transcripts",
        }
    }

    fn color(self) -> &'static str {
        match self {
            TimelineMetric::Lines => "#38bdf8",
            TimelineMetric::Commits => "#818cf8",
            TimelineMetric::Tokens => "#34d399",
        }
    }

    fn value(self, point: &PracticePoint) -> u64 {
        match self {
            TimelineMetric::Lines => point.lines_added as u64,
            TimelineMetric::Commits => point.commits as u64,
            TimelineMetric::Tokens => point.conversation_tokens as u64,
        }
    }
}

fn month_abbrev(month: &str) -> &str {
    match month {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        "12" => "Dec",
        _ => month,
    }
}

fn format_short_date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() == 3 {
        let yr = &parts[0][parts[0].len().saturating_sub(2)..];
        format!("{} {}", month_abbrev(parts[1]), yr)
    } else {
        iso.to_string()
    }
}

fn format_long_date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() == 3 {
        let day = parts[2].trim_start_matches('0');
        format!("{} {}, {}", month_abbrev(parts[1]), day, parts[0])
    } else {
        iso.to_string()
    }
}

fn format_commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn format_compact(n: u64) -> String {
    if n >= 1_000_000_000 {
        format!("{:.2}B", n as f64 / 1_000_000_000.0)
    } else if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn render_timeline_panel(metric: TimelineMetric, initially_active: bool) -> Markup {
    let points: Vec<&PracticePoint> = match metric {
        TimelineMetric::Tokens => PRACTICE_TIMELINE
            .iter()
            .filter(|p| p.conversation_tokens > 0)
            .collect(),
        _ => PRACTICE_TIMELINE.iter().collect(),
    };

    let values: Vec<u64> = points.iter().map(|p| metric.value(p)).collect();
    let total: u64 = values.iter().sum();
    let maximum: u64 = values.iter().copied().max().unwrap_or(0);
    let peak_idx = values
        .iter()
        .enumerate()
        .max_by_key(|(_, v)| *v)
        .map(|(i, _)| i)
        .unwrap_or(0);
    let peak_point = points.get(peak_idx).copied().unwrap_or(&PRACTICE_TIMELINE[0]);
    let coverage_start = points.first().map(|p| p.week).unwrap_or("2025-04-14");

    let width = 760.0_f64;
    let height = 240.0_f64;
    let pad_left = 58.0_f64;
    let pad_right = 18.0_f64;
    let pad_top = 24.0_f64;
    let pad_bottom = 36.0_f64;
    let inner_width = width - pad_left - pad_right;
    let inner_height = height - pad_top - pad_bottom;
    let count = points.len().max(1);
    let step = inner_width / count as f64;
    let bar_width = (step * 0.72).max(3.0);

    let y_ticks = [0.0_f64, 0.25, 0.5, 0.75, 1.0];

    let label_step = if count <= 8 { 1 } else { (count / 6).max(1) };
    let mut x_label_indices: Vec<usize> = (0..count).step_by(label_step).collect();
    if let Some(&last) = x_label_indices.last() {
        if last != count - 1 && (count - 1 - last) > 2 {
            x_label_indices.push(count - 1);
        }
    }

    let mut polyline_pts = String::new();
    for (idx, val) in values.iter().enumerate() {
        let ratio = if maximum == 0 {
            0.0
        } else {
            *val as f64 / maximum as f64
        };
        let cx = pad_left + (idx as f64) * step + step * 0.5;
        let cy = pad_top + inner_height - ratio * inner_height;
        if idx > 0 {
            polyline_pts.push(' ');
        }
        polyline_pts.push_str(&format!("{cx:.1},{cy:.1}"));
    }

    let peak_ratio = if maximum == 0 {
        0.0
    } else {
        maximum as f64 / maximum as f64
    };
    let peak_cx = pad_left + (peak_idx as f64) * step + step * 0.5;
    let peak_cy = pad_top + inner_height - peak_ratio * inner_height;
    let peak_anchor = if peak_cx > width - 140.0 { "end" } else { "start" };
    let peak_label_x = if peak_cx > width - 140.0 {
        peak_cx - 8.0
    } else {
        peak_cx + 8.0
    };

    let svg_title_id = format!("practice-chart-title-{}", metric.key());
    let svg_desc_id = format!("practice-chart-desc-{}", metric.key());

    html! {
        div
            class=(if initially_active { "practice-timeline-panel active" } else { "practice-timeline-panel" })
            data-timeline-panel=(metric.key())
            hidden[!initially_active]
        {
            div class="practice-timeline-total" aria-live="polite" style="margin-top: 24px;" {
                strong class="tabular-nums" { (format_compact(total)) }
                span { (metric.total_label()) " (" (format_commas(total)) " exact)" }
            }

            figure class="practice-chart-figure" {
                figcaption {
                    strong { (metric.title()) }
                    span { (metric.subtitle()) }
                }
                div class="practice-chart-frame" {
                    svg
                        viewBox="0 0 760 240"
                        role="img"
                        aria-labelledby={ (svg_title_id) " " (svg_desc_id) }
                    {
                        title id=(svg_title_id) { (metric.title()) }
                        desc id=(svg_desc_id) {
                            (metric.subtitle()) ". Peak week: " (format_long_date(peak_point.week)) " at " (format_commas(maximum)) "."
                        }

                        @for tick in y_ticks {
                            @let y = pad_top + inner_height - tick * inner_height;
                            @let tick_val = ((maximum as f64) * tick).round() as u64;
                            g {
                                line
                                    x1=(format!("{pad_left:.1}"))
                                    x2=(format!("{:.1}", width - pad_right))
                                    y1=(format!("{y:.1}"))
                                    y2=(format!("{y:.1}"))
                                    stroke="rgba(148, 163, 184, 0.16)"
                                    stroke-width="1" {}
                                text
                                    x=(format!("{:.1}", pad_left - 8.0))
                                    y=(format!("{:.1}", y + 3.5))
                                    text-anchor="end"
                                    fill="#94a3b8"
                                    font-family="ui-monospace, SFMono-Regular, Menlo, monospace"
                                    font-size="10"
                                {
                                    (format_compact(tick_val))
                                }
                            }
                        }

                        @for (idx, point) in points.iter().enumerate() {
                            @let val = values[idx];
                            @let bar_h = if maximum == 0 { 0.0 } else { (val as f64 / maximum as f64) * inner_height };
                            @let x = pad_left + (idx as f64) * step + (step - bar_width) * 0.5;
                            @let y = pad_top + inner_height - bar_h;
                            g {
                                rect
                                    x=(format!("{x:.1}"))
                                    y=(format!("{y:.1}"))
                                    width=(format!("{bar_width:.1}"))
                                    height=(format!("{bar_h:.1}"))
                                    rx="2"
                                    fill=(metric.color())
                                    fill-opacity=(if idx == peak_idx { "1.0" } else { "0.78" })
                                {
                                    title { (format_long_date(point.week)) ": " (format_commas(val)) }
                                }
                                @if x_label_indices.contains(&idx) {
                                    text
                                        x=(format!("{:.1}", pad_left + (idx as f64) * step + step * 0.5))
                                        y=(format!("{:.1}", height - 12.0))
                                        text-anchor="middle"
                                        fill="#94a3b8"
                                        font-family="ui-monospace, SFMono-Regular, Menlo, monospace"
                                        font-size="10"
                                    {
                                        (format_short_date(point.week))
                                    }
                                }
                            }
                        }

                        polyline
                            fill="none"
                            stroke=(metric.color())
                            stroke-width="1.75"
                            stroke-opacity="0.9"
                            points=(polyline_pts) {}

                        circle
                            cx=(format!("{peak_cx:.1}"))
                            cy=(format!("{peak_cy:.1}"))
                            r="4"
                            fill=(metric.color())
                            stroke="#07090d"
                            stroke-width="1.5" {}

                        text
                            x=(format!("{peak_label_x:.1}"))
                            y=(format!("{:.1}", (peak_cy - 6.0).max(12.0)))
                            text-anchor=(peak_anchor)
                            fill=(metric.color())
                            font-family="ui-monospace, SFMono-Regular, Menlo, monospace"
                            font-size="10"
                            font-weight="700"
                        {
                            "Peak: " (format_compact(maximum)) " (" (format_short_date(peak_point.week)) ")"
                        }
                    }
                }
            }

            div class="practice-chart-facts" {
                p {
                    span { "Coverage" }
                    (format_long_date(coverage_start)) " to August 13, 2026 (" (points.len()) " weeks)"
                }
                p {
                    span { "Peak week" }
                    (format_long_date(peak_point.week)) " | " (format_commas(maximum))
                }
                p {
                    span { "Source" }
                    (metric.source())
                }
            }
        }
    }
}

pub fn render_software_page() -> Markup {
    html! {
        div class="portrait-page practice-page" {
            header class="practice-hero page-boundary" {
                p class="kicker" { "Software and AI / the practice behind the work" }
                h1 {
                    (render_his_words("I followed the questions into code.", false))
                }
                p class="portrait-deck" {
                    "I began by asking GPT about consciousness in February 2023, brought structured measurement from Six Sigma and manufacturing into software, and built sovereign AI systems across 94 project trees and 4,701 workstation commits."
                }
            }

            section class="practice-metrics page-boundary" aria-label="Practice snapshot through August 13, 2026" {
                article {
                    strong class="tabular-nums" { "4,701" }
                    p class="practice-metric-label" { "workstation commits" }
                    p { "Distinct SHA-deduped commits across 94 project trees on local workstations and Grace Blackwell hardware." }
                }
                article {
                    strong class="tabular-nums" { "94" }
                    p class="practice-metric-label" { "project trees audited" }
                    p { "Independent repositories and local system trees traced across sixteen months of continuous delivery." }
                }
                article {
                    strong class="tabular-nums" { "79.9M" }
                    p class="practice-metric-label" { "AI I/O token ledger" }
                    p { "47.8M MobHub product tokens plus 32.1M retained human and assistant conversation tokens (separate from 76.6B coding-agent context)." }
                }
            }

            section class="token-ledger page-boundary" aria-labelledby="token-ledger-title" {
                header class="section-lead" {
                    p class="portrait-index" { "What I wrote and directed" }
                    div {
                        h2 id="token-ledger-title" {
                            (render_his_words("I turned conversation into operating work.", false))
                        }
                        p {
                            "I wrote prompts and briefs, supplied context, directed coding sessions, orchestrated product calls, and reviewed every output. The ledger separates human/product I/O (79.9M) from raw coding-agent context replay (76.6B)."
                        }
                    }
                }
                div class="token-ledger-grid" {
                    @for layer in TOKEN_LAYERS {
                        article {
                            strong class="tabular-nums" { (layer.value) }
                            h3 { (layer.label) }
                            p { (layer.body) }
                        }
                    }
                }
            }

            div class="page-boundary" {
                section class="practice-timeline" aria-labelledby="practice-timeline-title" {
                    header class="practice-timeline-header" {
                        div {
                            p class="portrait-index" { "What I made over time (70 weeks)" }
                            h2 id="practice-timeline-title" {
                                (render_his_words("I can see the work accumulate.", false))
                            }
                        }
                        div class="practice-timeline-total" {
                            strong class="tabular-nums" { "70 wks" }
                            span { "April 14, 2025 through August 13, 2026 across 94 SHA-deduped project trees" }
                        }
                    }

                    div class="practice-chart-controls" role="group" aria-label="Choose a timeline measure" {
                        button
                            type="button"
                            class="active"
                            data-timeline-metric="lines"
                            aria-pressed="true"
                            style="min-height: 44px;"
                        {
                            (TimelineMetric::Lines.button_label())
                        }
                        button
                            type="button"
                            data-timeline-metric="commits"
                            aria-pressed="false"
                            style="min-height: 44px;"
                        {
                            (TimelineMetric::Commits.button_label())
                        }
                        button
                            type="button"
                            data-timeline-metric="tokens"
                            aria-pressed="false"
                            style="min-height: 44px;"
                        {
                            (TimelineMetric::Tokens.button_label())
                        }
                    }

                    (render_timeline_panel(TimelineMetric::Lines, true))
                    (render_timeline_panel(TimelineMetric::Commits, false))
                    (render_timeline_panel(TimelineMetric::Tokens, false))

                    p class="practice-chart-note" {
                        "The final week covers August 10 through August 13, 2026. Each metric remains bound to its exact measurement unit and underlying source."
                    }
                }
            }

            section class="practice-workspaces" aria-labelledby="workspaces-title" {
                div class="page-boundary" {
                    header class="section-lead" {
                        p class="portrait-index" { "AI working environments (6 desks)" }
                        div {
                            h2 id="workspaces-title" { "I gave each tool a job." }
                            p {
                                "I assigned each environment a distinct responsibility, compared outputs across desks, repaired failures directly, and decided what crossed into production."
                            }
                        }
                    }
                    div class="workspace-grid" {
                        @for workspace in AI_WORKSPACES {
                            article {
                                p { (workspace.measure) }
                                h3 { (workspace.name) }
                                div { (workspace.body) }
                            }
                        }
                    }
                }
            }

            section class="practice-section page-boundary" aria-labelledby="working-set-title" {
                header class="section-lead" {
                    p class="portrait-index" { "Programs and experience" }
                    div {
                        h2 id="working-set-title" { "The working set I return to." }
                        p {
                            "Tools are chosen by what the architecture requires, from native Rust inference engines and GPU evaluation harnesses to community product interfaces."
                        }
                    }
                }
                div class="working-stack" {
                    @for group in WORKING_STACK {
                        article {
                            p class="chapter-tag" { (group.eyebrow) }
                            h3 { (group.title) }
                            p { (group.body) }
                            ul aria-label={ (group.title) " tools" } {
                                @for tool in group.tools {
                                    li { (tool) }
                                }
                            }
                            p class="stack-proof" { (group.proof) }
                        }
                    }
                }
            }

            section class="practice-section practice-method page-boundary" aria-labelledby="method-title" {
                header class="section-lead" {
                    p class="portrait-index" { "Measurement notes / snapshot August 13, 2026" }
                    div {
                        h2 id="method-title" { "How to read the numbers." }
                        p {
                            "Current lines on disk, historical git additions, unique commits, retained conversation text, product AI traffic, and coding-agent context answer different questions. They are presented side by side without conflating units."
                        }
                    }
                }
                div class="practice-method-grid" {
                    @for (idx, method) in PRACTICE_METHODS.iter().enumerate() {
                        article {
                            span { (format!("{:02}", idx + 1)) }
                            h3 { (method.title) }
                            p { (method.body) }
                        }
                    }
                }
            }

            section class="practice-closing page-boundary" {
                p class="portrait-index" { "The person inside the practice" }
                h2 {
                    (render_his_words("I still care most about what the work makes possible.", false))
                }
                p {
                    "Compiled code gives an idea discipline. Evidence keeps the record honest. The purpose stays human: build something reliable, preserve what matters, and help the next person take a solid step forward."
                }
                div class="portrait-actions" {
                    a class="portrait-link" href="/aien" { "Inspect AIEN Architecture" }
                    a class="portrait-link quiet" href="/atlas" { "Continue into Atlas" }
                    a class="portrait-link quiet" href="/evidence" { "Read the Evidence Record" }
                }
            }
        }
    }
}
