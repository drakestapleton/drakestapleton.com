use maud::{html, Markup};
use crate::pages::data::{CLAIMS, CLAIM_CATEGORIES, EVIDENCE_CLASSES};

pub fn render_evidence_page() -> Markup {
    let total_claims = CLAIMS.len();
    let initial_count_label = format!("Showing {} of {} claims", total_claims, total_claims);

    html! {
        div class="wrap portrait-wrap evidence-page" {
            header class="path-header evidence-header" {
                p class="kicker" { "EVIDENCE HUB · RECEIPTS, TELEMETRY & VERIFIED CLAIMS" }
                h1 { "Evidence, telemetry, and verified claims." }
                p class="portrait-deck" {
                    "I never ask anyone to take an engineering claim on faith. Every technical, architectural, and performance assertion across this site binds directly to physical silicon telemetry, public git source code, cryptographic receipts, or structured forensic audit logs."
                }
            }

            section class="silicon-receipt-banner" aria-labelledby="silicon-heading" {
                h2 id="silicon-heading" style="color: var(--ink-primary); margin: 0 0 8px; font: 600 20px/1.3 var(--sans);" {
                    "Physical Silicon Receipt: NVIDIA DGX Spark Grace Blackwell GB10 (2026-12-11)"
                }
                p {
                    "Run ID: "
                    code { "gb10_canonical_vfio_20261211" }
                    " (supersedes historical "
                    code { "gb10_canonical_1789907893_4d762" }
                    ", commit "
                    code { "c8dd81ad" }
                    ") | Platform: GB10 (sm_121, 100% Pure Seeded OM-2 over Zero-nvidia.ko VFIO) | Status: "
                    strong style="color: var(--accent-phosphor, #6ec69b);" { "VERIFIED (FULL_WORKLOAD_GPU_PASS, XID_DELTA=0)" }
                }
                div class="silicon-metrics-grid" {
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "750.94 tok/s" }
                        span { "Peak Continuous Batching (TinyLlama-1.1B BF16 at C=64, 1.36x over 553.14)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "3.696 microseconds" }
                        span { "Median Fork Latency (500 branches, 32,768-token prefix)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "500.0x" }
                        span { "Physical Memory Reduction (704.00 MiB vs 352,000 MiB naive)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "65.43 tok/s" }
                        span { "Live 32K Paged-KV GPU Decode Across 16 Forked Branches (0 CPU Fallback)" }
                    }
                }
                div class="silicon-receipt-footer" {
                    span {
                        "Parity & Negative Control: "
                        strong { "CPU FP32 top1=3681 PASS + lm_head corruption negative control PASS" }
                    }
                    span {
                        "Weights SHA-256: "
                        strong { "TinyLlama-1.1B-Chat-v1.0 BF16 (6e6001da...)" }
                    }
                    span {
                        "Physical Ethernet Audit (omega-telepathy 55dcfdb): "
                        strong { "60,000 live wire ops Spark 10GbE <-> Pi 5 1GbE (0 drops, 5,510 ops/s); 2-host ConnectX-7 RDMA = BLOCKED_HARDWARE / NOT_RUN." }
                    }
                }
                div class="claim-reproduce-box" {
                    "$ cd benchmarks/artifacts/gb10_canonical_vfio_20261211 && sha256sum -c SHA256SUMS"
                }
            }

            section class="silicon-receipt-banner" aria-labelledby="wave2-heading" style="margin-top: 24px;" {
                h2 id="wave2-heading" style="color: var(--ink-primary); margin: 0 0 8px; font: 600 20px/1.3 var(--sans);" {
                    "Wave 2 Planetary DroidNet x 4-Rung Flywheel Closure Receipt (2026-12-10)"
                }
                p {
                    "OMSC01 Capsule SHA-256: "
                    code { "c0187942f96038ed541d4b144642e5b8f51e4c2654bc27e3d7c3b9017839ee2d" }
                    " (3-node bit-exact MacBook == Spark == Pi 5, 1-bit tamper rc=61) | Status: "
                    strong style="color: var(--accent-phosphor, #6ec69b);" { "VERIFIED (GB10 VFIO XID_DELTA=0, NVIDIA_MODS=0; Unattached ASIC/FPGA/MI300X = NOT_RUN)" }
                }
                div class="silicon-metrics-grid" {
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "Gen-2: -61.3% / -70.2%" }
                        span { "Rung 1 GB10 VFIO sealed_test (om2_systems 2.313, lean4 1.373, drift=0, 12/12 leak=0)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "16/16 Ed25519 · 8/8 STARK" }
                        span { "Rung 2 Zero-Trust OMBN01 v2 (7 GCP + Pi 5, OMZG01 104b/128b root 0xd34282ceaed85e74)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "5.5 us p50 · 0 misses" }
                        span { "Rung 3 10,000-frame 5-continent + LAN -> GB10 reflex (9,506 doorbells, 0 unsafe, chain 1f9bd813)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "2,026 cells · 233.86 MHz" }
                        span { "Rung 4 Gate-level SAT/sim + ECP5-85F bitstream (e92d84d2) + 383 B ORESSD01 (94b8daa0)" }
                    }
                }
                div class="silicon-receipt-footer" {
                    span {
                        "Rung 1 Receipt: "
                        a href="https://github.com/drakestapleton/omega-proof-ai/blob/main/rung1/RECEIPT_EXP_RSI_002.md" target="_blank" rel="noopener noreferrer" { "omega-proof-ai/RECEIPT_EXP_RSI_002.md" }
                    }
                    span {
                        "Rung 2 Receipt: "
                        a href="https://github.com/drakestapleton/omega-droid-net/blob/main/docs/RECEIPT_RUNG2_OMBN01_V2_PLANETARY.md" target="_blank" rel="noopener noreferrer" { "omega-droid-net/RECEIPT_RUNG2_OMBN01_V2_PLANETARY.md" }
                    }
                    span {
                        "Rung 3-4 Receipts: "
                        a href="https://github.com/drakestapleton/omega-drv/blob/main/receipts/rung3_b2_planetary_wire_gb10_receipt.md" target="_blank" rel="noopener noreferrer" { "omega-drv/receipts" }
                    }
                }
            }

            section class="silicon-receipt-banner" aria-labelledby="library-yang-heading" style="margin-top: 24px;" {
                h2 id="library-yang-heading" style="color: var(--ink-primary); margin: 0 0 8px; font: 600 20px/1.3 var(--sans);" {
                    "Owl Library of Liberty & 4D SU(3) Yang-Mills Wave 10 Receipt (2026-12-11)"
                }
                p {
                    "Auto-synced from same-origin "
                    code { "/library-stats.json" }
                    " (zero manual header drift) plus "
                    code { "yang" }
                    " Wave 10 commit "
                    code { "b297625c" }
                    " (dual Lean 4 "
                    code { "0 sorry" }
                    " / "
                    code { "0 native_decide" }
                    " + bit-exact MacBook == Spark pure-OM-2 interval certifiers, "
                    code { "CPU_ONLY" }
                    ") | Status: "
                    strong style="color: var(--accent-phosphor, #6ec69b);" { "VERIFIED (Physical beta = 6.0, Crossover (1.1320, 13), & Continuum a -> 0 = OPEN)" }
                }
                div class="silicon-metrics-grid" {
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" data-lib-stat="dois-through" { "577 DOIs (through Paper #583)" }
                        span { "Live Zenodo DOIs in the Owl Library of Liberty (auto-synced)" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" data-lib-stat="theorems-plus" { "81,904+ Lean 4 theorems" }
                        span { "Verified Lean 4 theorems with 0 sorry and 0 native_decide" }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" data-lib-stat="controls-plus" { "5,497+ broken-model checks" }
                        span {
                            "Mandatory negative controls across "
                            span data-lib-stat="nodes-count" { "5 verification nodes" }
                        }
                    }
                    div class="silicon-metric-item" {
                        strong class="tabular-nums" { "[1.1320, 13] OPEN" }
                        span { "4D SU(3) Yang-Mills Wave 10 canyon (UV 15 -> 13, IR 1.1215 -> 1.1320; beta = 6.0 & a -> 0 OPEN)" }
                    }
                }
                div class="silicon-receipt-footer" {
                    span {
                        "Live Archive: "
                        a href="https://interplane.io/library/" target="_blank" rel="noopener noreferrer" { "interplane.io/library/" }
                    }
                    span {
                        "Auto-Synced JSON: "
                        a href="/library-stats.json" { "/library-stats.json" }
                        " (updated "
                        span data-lib-stat="updated-utc" { "2026-12-11T10:51:22Z" }
                        ")"
                    }
                    span {
                        "Yang-Mills Wave 10 Receipt: "
                        a href="https://github.com/drakestapleton/yang/blob/main/evidence/wave10_canyon/wave10_canyon_receipt.md" target="_blank" rel="noopener noreferrer" { "yang/evidence/wave10_canyon/wave10_canyon_receipt.md" }
                    }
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
                    strong { "Verification Honesty Note (VERIFIED vs REGENERATING vs BLOCKED_HARDWARE): " }
                    "Historical GB10 TinyLlama-1.1B receipt "
                    code { "gb10_canonical_1789907893_4d762" }
                    " has been superseded and promoted to "
                    strong { "VERIFIED" }
                    " via "
                    code { "gb10_canonical_vfio_20261211" }
                    " ("
                    code { "benchmarks-mv" }
                    " commit "
                    code { "c8dd81ad" }
                    ", 750.94 tok/s at C=64, 3.696 us p50 fork, 500.0x KV reduction, CPU FP32 parity + negative control PASS, XID_DELTA=0). Auxiliary Rust gateway/embedding suites not yet re-bundled remain "
                    strong { "REGENERATING" }
                    ", and 2-host ConnectX-7 RDMA NIC-bypass for "
                    code { "telepathy.om" }
                    " remains "
                    strong { "BLOCKED_HARDWARE / NOT_RUN" }
                    " (while physical Spark 10GbE <-> Pi 5 1GbE Ethernet verified 60,000 live wire ops at 0 drops)."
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
                                            (claim.source_url.trim_start_matches("https://").trim_start_matches("github.com/"))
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
                    "Honest engineering means keeping verified receipts, active regenerations, and partial archive gaps plainly separated, and never pretending a check ran when it did not."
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
