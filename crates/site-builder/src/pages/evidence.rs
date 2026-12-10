use maud::{html, Markup};
use crate::pages::data::{CLAIMS, CLAIM_CATEGORIES, EVIDENCE_CLASSES};

pub fn render_evidence_page() -> Markup {
    let total_claims = CLAIMS.len();
    let initial_count_label = format!("Showing {} of {} claims", total_claims, total_claims);

    html! {
        div class="wrap portrait-wrap evidence-page" {
            header class="path-header evidence-header" {
                p class="kicker" { "Canonical Trust Hub / Systems Verification Record" }
                h1 { "Evidence, telemetry, and verified claims." }
                p class="portrait-deck" {
                    "Every technical, architectural, and performance assertion across this site binds directly to physical silicon telemetry, public git source code, cryptographic receipts, or structured forensic audit logs."
                }
            }

            section class="silicon-receipt-banner" aria-labelledby="silicon-heading" {
                h2 id="silicon-heading" style="color: #f8fafc; margin: 0 0 8px; font: 600 20px/1.3 var(--sans);" {
                    "Physical Silicon Receipt: NVIDIA DGX Spark Grace Blackwell GB10"
                }
                p {
                    "Run ID: "
                    code { "gb10_canonical_1789907893_4d762" }
                    " | Platform: GB10 (sm_121, 128 GB Unified LPDDR5X, NVLink-C2C 900 GB/s) | Status: "
                    strong style="color: #fbbf24;" { "REGENERATING" }
                }
                div class="silicon-metrics-grid" {
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "553.14 tok/s" }
                        span { "Peak Continuous Batching (TinyLlama-1.1B at C=16)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "2.06 microseconds" }
                        span { "Median Fork Latency (500 branches, 32,768-token prefix)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "500.0x" }
                        span { "Physical Memory Reduction (704.00 MB vs 352,000 MB naive)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "13.04 microseconds" }
                        span { "Cold Fork to First Token (0 CPU Fallback)" }
                    }
                }
                div class="silicon-receipt-footer" {
                    span {
                        "Verification Rule: "
                        strong { "REGENERATING (stricter Sep 23, 2026 reproducibility bar)" }
                    }
                    span {
                        "Execution Mode: "
                        strong { "Zero CPU Fallback (Pure sm_121 Kernels)" }
                    }
                    span {
                        "Integrity Policy: "
                        strong { "Benchmarks marked REGENERATING remain under active bundle re-verification before final promotion." }
                    }
                }
                div class="claim-reproduce-box" {
                    "$ cd benchmarks && cargo run --release --bin bench_canonical_suite"
                }
            }

            section class="evidence-section" aria-labelledby="classes-title" {
                p class="portrait-index" { "Evidentiary standard" }
                h2 id="classes-title" { "The evidence hierarchy: six distinct classes." }
                p style="color: var(--copy); margin: 0 0 28px; max-width: 800px;" {
                    "Evidence classes separate independently runnable reproductions from source inspections, formal manuscripts, frozen private audits, workstation commit histories, and first-person intent records."
                }
                div class="evidence-class-grid" {
                    @for class_def in EVIDENCE_CLASSES {
                        article class="evidence-class" {
                            p class="evidence-status" { (class_def.key) " | " (class_def.trust_level) }
                            h3 { (class_def.label) }
                            p { (class_def.description) }
                        }
                    }
                }
            }

            section class="evidence-section" aria-labelledby="claims-catalog-title" {
                p class="portrait-index" { "Structured Claims Catalog" }
                h2 id="claims-catalog-title" { "Verifiable systems claims index." }
                p style="color: var(--copy); margin: 0 0 24px; max-width: 820px;" {
                    "Filter claims by category, search by metric or source path, or link directly to any claim ID anchor. Every record carries its evidence class, verification date, and honest status."
                }

                div class="evidence-notice" role="note" {
                    strong { "Verification Honesty Note (REGENERATING vs VERIFIED): " }
                    "Under the September 23, 2026 evidence standard, benchmark claims tied to "
                    code { "gb10_canonical_1789907893_4d762" }
                    " and related throughput suites are marked "
                    strong { "REGENERATING" }
                    " while their frozen reproduction bundles undergo deterministic parity re-verification. Source-verified architecture checks and frozen audit evaluations remain "
                    strong { "VERIFIED" }
                    " or "
                    strong { "DOCUMENTED" }
                    "."
                }

                div class="claim-filters" role="group" aria-label="Filter claims by category" {
                    button
                        type="button"
                        class="claim-filter-btn active"
                        data-claim-filter="ALL"
                        aria-pressed="true"
                        style="min-height: 44px;"
                    {
                        "All Categories"
                    }
                    @for category in CLAIM_CATEGORIES {
                        button
                            type="button"
                            class="claim-filter-btn"
                            data-claim-filter=(category)
                            aria-pressed="false"
                            style="min-height: 44px;"
                        {
                            (category)
                        }
                    }
                }

                div style="display: flex; flex-wrap: wrap; gap: 12px; align-items: center; margin-bottom: 16px;" {
                    label for="claim-search-input" style="font-family: var(--mono); font-size: 12px; font-weight: 700; color: var(--navy);" {
                        "Search claims:"
                    }
                    input
                        id="claim-search-input"
                        type="search"
                        data-claim-search
                        aria-label="Search verified claims by metric, hash, or source"
                        style="flex: 1 1 220px; min-width: 0;";
                    button
                        type="button"
                        data-claim-reset
                        class="claim-filter-btn"
                        style="min-height: 44px;"
                    {
                        "Reset Filters"
                    }
                }

                p data-claim-count aria-live="polite" style="font-family: var(--mono); font-size: 12px; color: var(--muted); margin: 0 0 20px;" {
                    (initial_count_label)
                }

                div class="claims-grid" {
                    @for claim in CLAIMS {
                        article class="claim-card" id=(claim.id) data-category=(claim.category) {
                            div class="claim-card-header" {
                                div class="claim-badges" {
                                    span class="claim-badge-class" { (claim.evidence_class) }
                                    span class="claim-badge-category" { (claim.category) }
                                    span class=(
                                        if claim.status == "VERIFIED" || claim.status == "DOCUMENTED" {
                                            "claim-status-verified"
                                        } else {
                                            "claim-status-regenerating"
                                        }
                                    ) {
                                        (claim.status) " (" (claim.public_status) ")"
                                    }
                                }
                                a href={ "#" (claim.id) } class="claim-id-anchor" title="Direct link to this claim" {
                                    "#" (claim.id)
                                }
                            }

                            h3 { (claim.short_claim) }
                            p class="claim-full-text" { (claim.full_wording) }

                            @if let Some(cmd) = claim.repro_cmd {
                                div class="claim-reproduce-box" {
                                    "$ " (cmd)
                                }
                            }

                            div class="claim-footer-meta" {
                                span {
                                    "Period: "
                                    strong { (claim.date_or_period) }
                                }
                                span {
                                    "Verified: "
                                    strong { (claim.verification_date) }
                                }
                                span {
                                    "Source: "
                                    @if claim.source_url.starts_with("http") {
                                        a href=(claim.source_url) target="_blank" rel="noopener noreferrer" {
                                            (claim.source_url.trim_start_matches("https://github.com/"))
                                        }
                                    } @else {
                                        code { (claim.source_url) }
                                    }
                                }
                                @if let Some(hash) = claim.artifact_hash {
                                    span class="claim-hash-tag" { "Artifact: " (hash) }
                                }
                            }
                        }
                    }
                }

                div class="card claim-empty-state" data-claim-empty hidden {
                    p class="claim-empty-title" {
                        "No claims match the active category and search query."
                    }
                    p class="claim-empty-copy" {
                        "Clear the search field or choose Reset Filters to view all recorded claims."
                    }
                }
            }

            section class="evidence-section" aria-labelledby="audit-scope-title" {
                p class="portrait-index" { "Workstation forensic audit scope" }
                h2 id="audit-scope-title" { "4,701 commits across 94 project trees, plus explicit export boundaries." }
                p style="color: var(--copy); margin: 0 0 24px; max-width: 820px;" {
                    "Between April 2025 and August 2026, SHA-deduped workstation git ledgers document 4,701 unique commits across 94 project trees. Where source archives remain incomplete, the audit marks those gaps as PARTIAL rather than extrapolating."
                }
                div class="audit-metrics" aria-label="Workstation forensic audit metrics" {
                    div class="audit-metric" {
                        strong class="tabular-nums" { "4,701" }
                        span { "SHA-deduped workstation commits across 94 project trees" }
                    }
                    div class="audit-metric" {
                        strong class="tabular-nums" { "94" }
                        span { "Distinct local and cluster project trees audited" }
                    }
                    div class="audit-metric" {
                        strong class="tabular-nums" { "180" }
                        span { "Merged pull requests verified across core product repos" }
                    }
                    div class="audit-metric" {
                        strong class="tabular-nums" { "PARTIAL" }
                        span { "Export coverage status: full ChatGPT archive export pending" }
                    }
                }

                div class="evidence-notice" role="note" {
                    strong { "PARTIAL Export Gap Disclosure: " }
                    "Detailed session transcripts cover Claude Code (760 sessions), Codex (1,380 threads), and Grok Build (1,461 sessions). Earlier ChatGPT work from February 2023 onward is preserved via 16 reconstructed historical notes; the complete official ChatGPT account export remains pending to supply lifetime message and token totals."
                }
            }

            section class="evidence-section" aria-labelledby="findings-title" {
                p class="portrait-index" { "Forensic findings" }
                h2 id="findings-title" { "Documented production and evaluation systems." }
                div class="finding-list" {
                    article class="finding" {
                        span { "01" }
                        div {
                            h3 { "MobHub and DefiantMob reached live production" }
                            p {
                                "Retrieved histories document 94 merged pull requests for DefiantMob across 250 commits, plus 24 merged pull requests and a verified Raspberry Pi auto-deployment path for MobHub."
                            }
                        }
                    }
                    article class="finding" {
                        span { "02" }
                        div {
                            h3 { "Atlas Harness established 62 merged governance changes" }
                            p {
                                "Workstation records capture 64 Atlas Harness pull-request records (62 merges) spanning durable jobs, provider adapters, operator boards, encrypted Context Vault storage, and personal-model lifecycle controls."
                            }
                        }
                    }
                    article class="finding" {
                        span { "03" }
                        div {
                            h3 { "AEGIS passed 59 of 62 checks in frozen evaluation" }
                            p {
                                "The August 20, 2026 AEGIS defender adapter scored 59/62 (95.2%): 45/45 on tool use, 8/10 on coding, 3/4 on science, and 3/3 on authorized cybersecurity containment."
                            }
                        }
                    }
                    article class="finding" {
                        span { "04" }
                        div {
                            h3 { "Hardware TPM 2.0 keeps persistent disk free of plaintext secrets" }
                            p {
                                "API keys and credentials resolve dynamically into volatile process memory via /dev/tpmrm0 on Linux and Secure Enclave / Keychain on Apple Silicon, verified by tier-1 test suites."
                            }
                        }
                    }
                }
            }

            section class="portrait-closing compact" {
                p class="portrait-index" { "Systems Record" }
                h2 { "Built, operated, and measured directly on hardware." }
                p {
                    "Technical accountability means keeping verified receipts, active regenerations, and partial archive gaps plainly separated."
                }
                div class="portrait-actions" {
                    a class="portrait-link" href="/software" { "Inspect the Software Practice" }
                    a class="portrait-link quiet" href="/works/research" { "Read the Inference Research" }
                    a class="portrait-link quiet" href="/" { "Return Home" }
                }
            }
        }
    }
}
