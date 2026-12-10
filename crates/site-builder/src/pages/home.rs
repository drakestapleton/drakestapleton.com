use maud::{html, Markup};
use crate::components::telemetry::render_telemetry_bar;
use crate::components::voicemark::render_his_words;

fn render_flywheel_svg() -> Markup {
    html! {
        svg
            class="flywheel-svg-desktop"
            viewBox="0 0 1080 184"
            role="img"
            aria-label="4-Rung Closed-Loop Flywheel schematic: Rung 01 OMSC01 to OLLMSP01/02, Rung 02 OMBN01 Capsule Bounty Collider, Rung 03 OMAP01 Bare-Metal Cyber-Physical Reflex Appliance, and Rung 04 ORESSD01 under 4 KiB Seed Crystal feeding verified witnesses and killed negative controls back into the next RLVR epoch"
        {
            defs {
                marker id="fw-arrow-cyan" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#38bdf8" {}
                }
                marker id="fw-arrow-green" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#34d399" {}
                }
                marker id="fw-arrow-amber" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#f59e0b" {}
                }
            }

            // Rung 01
            rect x="14" y="18" width="234" height="92" rx="8" fill="#111722" stroke="#38bdf8" stroke-width="1.6" {}
            circle cx="226" cy="36" r="4" fill="#34d399" {}
            text x="30" y="42" fill="#38bdf8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 01 · OMSC01" }
            text x="30" y="68" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Verifiable-Reward RSI" }
            text x="30" y="92" fill="#94a3b8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "633 .omp · E=0 / E>0" }

            // Connector 1 -> 2
            line x1="248" y1="64" x2="282" y2="64" stroke="#38bdf8" stroke-width="1.8" marker-end="url(#fw-arrow-cyan)" {}

            // Rung 02
            rect x="288" y="18" width="234" height="92" rx="8" fill="#111722" stroke="#34d399" stroke-width="1.6" {}
            circle cx="500" cy="36" r="4" fill="#34d399" {}
            text x="304" y="42" fill="#34d399" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 02 · OMBN01" }
            text x="304" y="68" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Capsule Bounty Collider" }
            text x="304" y="92" fill="#94a3b8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "K_6 mesh · rc=61 · 409" }

            // Connector 2 -> 3
            line x1="522" y1="64" x2="556" y2="64" stroke="#34d399" stroke-width="1.8" marker-end="url(#fw-arrow-green)" {}

            // Rung 03
            rect x="562" y="18" width="234" height="92" rx="8" fill="#111722" stroke="#f59e0b" stroke-width="1.6" {}
            circle cx="774" cy="36" r="4" fill="#f59e0b" {}
            text x="578" y="42" fill="#f59e0b" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 03 · OMAP01" }
            text x="578" y="68" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Cyber-Physical Reflex" }
            text x="578" y="92" fill="#94a3b8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "991.23 TF · 5.8 µs p50" }

            // Connector 3 -> 4
            line x1="796" y1="64" x2="830" y2="64" stroke="#f59e0b" stroke-width="1.8" marker-end="url(#fw-arrow-amber)" {}

            // Rung 04
            rect x="836" y="18" width="230" height="92" rx="8" fill="#111722" stroke="#818cf8" stroke-width="1.6" {}
            circle cx="1044" cy="36" r="4" fill="#34d399" {}
            text x="852" y="42" fill="#818cf8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 04 · ORESSD01" }
            text x="852" y="68" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Silicon Co-Design" }
            text x="852" y="92" fill="#94a3b8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "< 4 KiB · chips.tsv · INV-9" }

            // Closed-loop feedback path
            path
                d="M 951 110 V 144 H 131 V 116"
                fill="none"
                stroke="#38bdf8"
                stroke-width="1.5"
                stroke-dasharray="6 5"
                marker-end="url(#fw-arrow-cyan)" {}

            rect x="242" y="132" width="596" height="24" rx="4" fill="#07090d" stroke="#1e293b" stroke-width="1" {}
            text
                x="540"
                y="148"
                text-anchor="middle"
                fill="#34d399"
                font-family="ui-monospace, SFMono-Regular, Menlo, monospace"
                font-size="10.5"
                font-weight="700"
            {
                "CLOSED-LOOP FLYWHEEL: VERIFIED .OMP WITNESSES & KILLED NEG_CTRL_* -> NEXT RLVR EPOCH"
            }
        }
        svg
            class="flywheel-svg-mobile"
            viewBox="0 0 340 436"
            role="img"
            aria-label="Mobile vertical 4-Rung Closed-Loop Flywheel schematic from Rung 01 OMSC01 through Rung 04 ORESSD01 looping back to Rung 01"
        {
            defs {
                marker id="fw-m-cyan" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#38bdf8" {}
                }
                marker id="fw-m-green" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#34d399" {}
                }
                marker id="fw-m-amber" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#f59e0b" {}
                }
            }
            // Rung 01
            rect x="12" y="10" width="292" height="76" rx="8" fill="#111722" stroke="#38bdf8" stroke-width="1.6" {}
            text x="26" y="31" fill="#38bdf8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 01 · OMSC01 -> OLLMSP01/02" }
            text x="26" y="53" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Verifiable-Reward RSI" }
            text x="26" y="73" fill="#94a3b8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "633 .omp · E=0 / E>0" }
            line x1="158" y1="86" x2="158" y2="108" stroke="#38bdf8" stroke-width="1.8" marker-end="url(#fw-m-cyan)" {}

            // Rung 02
            rect x="12" y="112" width="292" height="76" rx="8" fill="#111722" stroke="#34d399" stroke-width="1.6" {}
            text x="26" y="133" fill="#34d399" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 02 · OMBN01 / DROID-NET" }
            text x="26" y="155" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Capsule Bounty Collider" }
            text x="26" y="175" fill="#94a3b8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "K_6 mesh · rc=61 · replay -> 409" }
            line x1="158" y1="188" x2="158" y2="210" stroke="#34d399" stroke-width="1.8" marker-end="url(#fw-m-green)" {}

            // Rung 03
            rect x="12" y="214" width="292" height="76" rx="8" fill="#111722" stroke="#f59e0b" stroke-width="1.6" {}
            text x="26" y="235" fill="#f59e0b" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 03 · OMAP01 APPLIANCE" }
            text x="26" y="257" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Cyber-Physical Reflex" }
            text x="26" y="277" fill="#94a3b8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "991.23 TF · 5.8 µs p50 · INV-1..9" }
            line x1="158" y1="290" x2="158" y2="312" stroke="#f59e0b" stroke-width="1.8" marker-end="url(#fw-m-amber)" {}

            // Rung 04
            rect x="12" y="316" width="292" height="76" rx="8" fill="#111722" stroke="#818cf8" stroke-width="1.6" {}
            text x="26" y="337" fill="#818cf8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 04 · ORESSD01 < 4 KiB SEED" }
            text x="26" y="359" fill="#f1f5f9" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Silicon Co-Design" }
            text x="26" y="379" fill="#94a3b8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "omc_stage1==stage2 · chips.tsv · INV-9" }

            // Vertical return loop on right rail
            path d="M 304 354 H 324 V 48 H 308" fill="none" stroke="#38bdf8" stroke-width="1.6" stroke-dasharray="5 4" marker-end="url(#fw-m-cyan)" {}
            rect x="12" y="404" width="316" height="24" rx="4" fill="#0c1017" stroke="#1e293b" stroke-width="1" {}
            text x="170" y="420" text-anchor="middle" fill="#34d399" font-family="ui-monospace, Menlo, monospace" font-size="9.5" font-weight="700" { "VERIFIED .OMP + KILLED NEG_CTRL_* -> NEXT EPOCH" }
        }
    }
}

pub fn render_home_page() -> Markup {
    html! {
        div class="home-page" {
            // Live Silicon Instrument Telemetry Bar
            (render_telemetry_bar())

            // Hero Section: Silicon Instrument Panel
            section class="hero-section" aria-labelledby="hero-heading" {
                div class="hero-inner" {
                    p class="eyebrow" {
                        span class="eyebrow-dot" aria-hidden="true" {}
                        "SILICON INSTRUMENT PANEL · CONSTITUTIONAL LAWMAKER · MACHINE-NATIVE HABITAT"
                    }
                    h1 id="hero-heading" class="hero-title" {
                        "M. Drake Stapleton"
                        span class="hero-title-accent" {
                            "Constitutional Lawmaker for bare-silicon intelligence."
                        }
                    }
                    p class="hero-subtitle" {
                        "Freedom Fighter · AI Architect & Operator · Born 1994 · Tennessee to Springfield, Missouri"
                    }
                    p class="hero-lead" {
                        "I build a self-expanding discovery and physical-control engine on bare Grace Blackwell silicon: pure seeded Omega ("
                        code { "OM-2" }
                        "), machine-checked Lean 4 proofs, zero-CUDA SM121 schedules, and fail-closed hardware appliances. As implementation labor drops toward zero, my role is constitutional lawmaking: writing the exact invariants ("
                        code { "INV-1..9" }
                        "), load-bearing broken-model negative controls ("
                        code { "neg_ctrl_*" }
                        "), and hardware lock grants."
                    }

                    div class="zero-ask-strip" role="note" aria-label="Zero-ask pledge" {
                        span {
                            strong { "Zero-ask pledge: " }
                            "Nothing for sale. No login, no email wall, no waitlist, no cookies, no telemetry, and no trackers."
                        }
                        span class="zero-ask-pill" { "VERIFY IN DEVTOOLS -> NETWORK" }
                    }

                    div class="hero-actions" {
                        a href="/evidence" class="btn btn-primary" { "Inspect Verification Receipts" }
                        a href="/works" class="btn btn-secondary" { "Explore Works" }
                        a href="/research" class="btn btn-secondary" { "Read Inference Research" }
                        a href="/interest" class="btn btn-secondary" { "Start a Conversation" }
                    }

                    div class="hero-cross-links" aria-label="Unified platform links" {
                        span { "Unified surfaces:" }
                        a href="https://www.aienos.com/" target="_blank" rel="noopener noreferrer" { "AienOS (aienos.com)" }
                        span aria-hidden="true" { "·" }
                        a href="https://interplane.io/" target="_blank" rel="noopener noreferrer" { "Interplane (interplane.io)" }
                        span aria-hidden="true" { "·" }
                        a href="https://interplane.io/explore" target="_blank" rel="noopener noreferrer" { "Interplane Forge" }
                        span aria-hidden="true" { "·" }
                        a href="/llms.txt" { "llms.txt" }
                    }

                    // 4-Tile Live Silicon & Epistemic Telemetry Strip
                    div class="sip-telemetry-grid" aria-label="Silicon and epistemic telemetry summary" {
                        article class="sip-metric-card" {
                            p class="sip-metric-kicker" { "OMSC01 CAPSULES" }
                            p class="sip-metric-value tabular-nums" {
                                "633"
                                span class="sip-metric-unit" { ".omp" }
                            }
                            p class="sip-metric-sub" { "576/576 Owl capsules + 21 neg_ctrl_*" }
                            p class="sip-metric-note" {
                                "672-byte Goldilocks-field witnesses, 14 omega-drv contracts, 23 Lean theorems, 17 adv_fault kills (2026-12-10)."
                            }
                        }

                        article class="sip-metric-card" {
                            p class="sip-metric-kicker" { "GB10 SM121 SILICON" }
                            p class="sip-metric-value tabular-nums" {
                                "991.23"
                                span class="sip-metric-unit" { "TFLOP/s" }
                            }
                            p class="sip-metric-sub" { "Bare-metal OMMA & 941.17 TF NVFP4" }
                            p class="sip-metric-note" {
                                "Zero-CUDA SM121 tensor path on DGX Spark with 10 microsecond CPU-GPU ring and XID_DELTA=0 (2026-12-10)."
                            }
                        }

                        article class="sip-metric-card is-phosphor" {
                            p class="sip-metric-kicker" { "PLANETARY REFLEX" }
                            p class="sip-metric-value tabular-nums" {
                                "5.5"
                                span class="sip-metric-unit" { "microseconds" }
                            }
                            p class="sip-metric-sub" { "10,000 live 5-continent + LAN frames" }
                            p class="sip-metric-note" {
                                "9,506 GB10 VFIO doorbells, 494 hostile frames blocked inline, 0 unsafe doorbells, 0 misses > 100 microseconds, XID_DELTA=0 (2026-12-10)."
                            }
                        }

                        article class="sip-metric-card is-indigo" {
                            p class="sip-metric-kicker" { "EPISTEMIC FLOOR" }
                            p class="sip-metric-value tabular-nums" {
                                "0 sorry"
                                span class="sip-metric-unit" { "XID=0" }
                            }
                            p class="sip-metric-sub" { "Fail-closed proof gate" }
                            p class="sip-metric-note" {
                                "0 native_decide, "
                                span class="nowrap-token" { "-DwarningAsError=true" }
                                ", 1-bit tamper -> "
                                span class="nowrap-token" { "rc=61" }
                                ", replay -> 409 (2026-12-10)."
                            }
                        }
                    }
                }
            }

            // Section 2: 4-Rung Closed-Loop Flywheel Architecture Map
            section class="flywheel-section" id="flywheel" aria-labelledby="flywheel-heading" {
                div class="flywheel-shell" {
                    div class="section-header" {
                        p class="eyebrow" {
                            span class="eyebrow-dot" aria-hidden="true" {}
                            "ARCHITECTURE MAP · 4-RUNG CLOSED-LOOP FLYWHEEL"
                        }
                        h2 id="flywheel-heading" { "Closed-loop self-play from formal proofs to bare silicon." }
                        p class="section-desc" {
                            "Every capsule, kernel schedule, and distributed work unit feeds back into the next generation of models and bare-metal appliances. Each rung separates what is VERIFIED today from what remains OPEN / NOT BUILT YET."
                        }
                    }

                    div class="flywheel-svg-box" {
                        (render_flywheel_svg())
                    }

                    div class="flywheel-grid" {
                        article class="flywheel-card rung-1" {
                            div class="flywheel-card-top" {
                                span class="flywheel-rung-tag" { "RUNG 01 · OMSC01" }
                                div class="status-pill-group" {
                                    span class="status-pill is-verified" { "GEN-2 GB10 PASS" }
                                    span class="status-pill is-verified" { "7/7 W^X PARITY" }
                                }
                            }
                            h3 { "Verifiable-Reward RSI Loop" }
                            p {
                                "Live 48-SM GB10 VFIO closed-loop RSI ("
                                code { "EXP-RSI-001" }
                                " -> "
                                code { "EXP-RSI-002" }
                                ") converged with 102 promotes, 12/12 streaming leak audits ("
                                code { "collisions=0" }
                                "), and strict Gen-2 improvement ("
                                code { "om2_systems 5.978 -> 2.327 -> 2.313" }
                                "; "
                                code { "lean4_canyon 4.613 -> 1.391 -> 1.373" }
                                ", "
                                code { "drift=0" }
                                ", "
                                code { "XID_DELTA=0" }
                                "). Companion "
                                code { "qwen3.6-35b" }
                                " + "
                                code { "BCG-TR" }
                                " crossed the 24-task sealed semantic/proof holdout (Lean 4.36.0 3/12 -> 4/12, OM-2 5/5 binary I/O; 10M spine capacity ceiling 0/12 reported honestly; 7/7 GCP x86_64 Wormhole W^X parity "
                                code { "0x4c30641e807605ad" }
                                "). Capsule SHA: "
                                code { "c0187942" }
                                "."
                            }
                        }

                        article class="flywheel-card rung-2" {
                            div class="flywheel-card-top" {
                                span class="flywheel-rung-tag" { "RUNG 02 · OMBN01" }
                                div class="status-pill-group" {
                                    span class="status-pill is-verified" { "5-CONTINENT PASS" }
                                    span class="status-pill is-verified" { "OMZG01 104b/128b" }
                                }
                            }
                            h3 { "Trustless Capsule Bounty Collider" }
                            p {
                                "Zero-trust "
                                code { "OMBN01" }
                                " v2 removes caller score trust completely ("
                                code { "RLIMIT_FSIZE=0" }
                                " sandbox, pinned verifier/input SHA-256 "
                                code { "rc=62" }
                                ", non-zero verifier "
                                code { "rc=63" }
                                ", 10/10 negative controls & Lean 4.36.0 "
                                code { "neg_ctrl_forged_claimed_score" }
                                "). All 7 GCP x86_64 regions + Pi 5 settled 16/16 Ed25519 receipts (LABS N=67 merit 6.1493, CA R=12, YM 1001/1002, W^X 3002) with 8/8 bit-exact Goldilocks "
                                code { "OMZG01" }
                                " FRI STARK fold ("
                                code { "0xd34282ceaed85e74" }
                                ", 1-bit tamper "
                                code { "rc=61" }
                                ") + 2-region partition/OMAE03 heal + 3-platform offline verification. Queue C MI300X silicon: "
                                span class="status-inline-open" { "NOT_RUN" }
                                "."
                            }
                        }

                        article class="flywheel-card rung-3" {
                            div class="flywheel-card-top" {
                                span class="flywheel-rung-tag" { "RUNG 03 · OMAP01" }
                                div class="status-pill-group" {
                                    span class="status-pill is-verified" { "10K WIRE GB10 PASS" }
                                    span class="status-pill is-verified" { "0 UNSAFE DOORBELLS" }
                                }
                            }
                            h3 { "Bare-Metal Cyber-Physical Reflex Appliance" }
                            p {
                                "Pure-OM-2 "
                                code { "omap_wire_bridge.om" }
                                " ingested 10,000 live authenticated "
                                code { "OMTN01/OMBG01" }
                                " frames (1,000 Pi 5 LAN + 9,000 6-exit 5-continent WAN) into Spark's live 48-SM GB10 VFIO reflex ring with mounted "
                                code { "om2_systems_v2.sp2" }
                                " policy and inline Aegis "
                                code { "INV-1..9" }
                                ": 9,506 live doorbells, 494 hostile frames blocked (67 401, 67 409, 360 INV faults), "
                                code { "unsafe_gpu_doorbells=0" }
                                ", "
                                code { "misses_100us=0" }
                                " (5.5 us p50, 22.6 us max, "
                                code { "XID_DELTA=0" }
                                "). Chain SHA "
                                code { "1f9bd813" }
                                " verified 8/8 globally ("
                                code { "rc=61" }
                                " tamper). Daily-driver "
                                code { "aienux" }
                                ": "
                                span class="status-inline-open" { "PRE-ALPHA" }
                                "."
                            }
                        }

                        article class="flywheel-card rung-4" {
                            div class="flywheel-card-top" {
                                span class="flywheel-rung-tag" { "RUNG 04 · ORESSD01" }
                                div class="status-pill-group" {
                                    span class="status-pill is-verified" { "GATE-SIM & ECP5 PASS" }
                                    span class="status-pill is-verified" { "383 B COLD-BOOT" }
                                }
                            }
                            h3 { "Seed-Crystal Computing & Silicon Co-Design" }
                            p {
                                "Yosys 2,026-cell ("
                                code { "sm121" }
                                ") & 2,027-cell ("
                                code { "future-chip-2035" }
                                ") post-synthesis gate-level SAT + Icarus + Verilator equivalence ("
                                code { "blocked_faults=7, illegal_grants=0" }
                                ", broken "
                                code { "INV-9" }
                                " caught "
                                code { "rc=1" }
                                "); open Lattice ECP5-85F bitstream ("
                                code { "302,665 B" }
                                ", "
                                code { "Fmax=233.86 MHz" }
                                ", SHA "
                                code { "e92d84d2" }
                                ", "
                                code { "ecpunpack" }
                                " verified); 1-script 383 B "
                                code { "ORESSD01" }
                                " ("
                                code { "94b8daa0" }
                                ") + "
                                code { "omc" }
                                " fixed-point ("
                                code { "28fca13d" }
                                ") cold-boot across all 4 rungs. Physical FPGA flash & ASIC tape-out: "
                                span class="status-inline-open" { "NOT_RUN" }
                                "."
                            }
                        }
                    }
                }
            }

            // Section 3: Side-by-Side Verify It Yourself vs Explicit Honest Limits
            section class="verify-limits-section" id="verify" aria-labelledby="verify-heading" {
                div class="verify-limits-grid" {
                    article class="verify-panel" {
                        span class="panel-badge is-verify" { "VERIFY IT YOURSELF TODAY" }
                        h2 id="verify-heading" { "Inspect the compiler, receipts, and static build directly." }
                        p {
                            "Every claim links to source code, SHA-256 checksums, or a runnable local verification step on Apple Silicon macOS (Homebrew), Linux, or WSL 2."
                        }
                        pre class="verify-cmd-box" {
                            "# Install pure-Omega omc on Apple Silicon macOS\nbrew tap drakestapleton/omega \\\n  https://interplane.io/drakestapleton/homebrew-omega.git\nbrew install drakestapleton/omega/omc\n\n# Verify this personal site locally (36 routes, 0 trackers)\ncargo test --manifest-path crates/site-builder/Cargo.toml\ncargo run --release \\\n  --manifest-path crates/site-builder/Cargo.toml \\\n  -- verify dist"
                        }
                        div class="panel-links" {
                            a href="/evidence" { "Open Evidence Hub ->" }
                            a href="https://interplane.io/omega/" target="_blank" rel="noopener noreferrer" { "Omega Downloads ->" }
                            a href="https://www.aienos.com/si-2/" target="_blank" rel="noopener noreferrer" { "SI 2.0 Ledger ->" }
                        }
                    }

                    article class="limits-panel" {
                        span class="panel-badge is-limits" { "OPEN · NOT BUILT YET · HONEST BOUNDARIES" }
                        h2 { "What is NOT built, NOT run, or still regenerating." }
                        p {
                            "I keep open engineering work, physical hardware walls, and historical re-verification bundles explicitly labeled beside verified receipts."
                        }
                        ul class="limits-list" {
                            li {
                                strong { "Unattached physical hardware (NOT_RUN): " }
                                "Physical USB Lattice ECP5 FPGA board flashing, ASIC silicon tape-out, physical "
                                code { "amd-cdna3" }
                                " (MI300X) Queue C execution, physical UEFI USB boot, and daily-driver "
                                code { "aienux" }
                                " remain explicitly "
                                strong { "NOT_RUN / PRE-ALPHA" }
                                " (Rungs 1-4 software, 5-continent mesh, live GB10 VFIO, gate-level SAT/sim, and deterministic ECP5 bitstream are verified in Wave 2 capsule "
                                code { "c0187942" }
                                ")."
                            }
                            li {
                                strong { "Historical GB10 benchmark receipt: " }
                                "Earlier TinyLlama-1.1B continuous-batching telemetry ("
                                code { "gb10_canonical_1789907893_4d762" }
                                ": 553.14 tok/s, 2.06 microsecond fork, 500.0x reduction) remains "
                                strong { "REGENERATING" }
                                " under the stricter September 23, 2026 reproducibility bar."
                            }
                            li {
                                strong { "Workstation archive boundary: " }
                                "My 4,701-commit / 94-tree audit ("
                                code { "79.9M" }
                                " AI I/O tokens) remains "
                                strong { "PARTIAL" }
                                " until the complete official ChatGPT account export is archived."
                            }
                            li {
                                strong { "Open physical & math gaps: " }
                                "Multi-host RDMA fabric for "
                                code { "telepathy.om" }
                                " remains "
                                strong { "NOT_RUN" }
                                "; continuous-spacetime 4D SU(3) Yang-Mills mass-gap closure across "
                                code { "[1.1215, 15]" }
                                " remains "
                                strong { "OPEN" }
                                "."
                            }
                        }
                        div class="panel-links" {
                            a href="/evidence" { "Full Claims & Boundary Audit ->" }
                            a href="/software" { "Practice Measurement Notes ->" }
                        }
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
                        p class="eyebrow" {
                            span class="eyebrow-dot" aria-hidden="true" {}
                            "SYSTEM BOUNDARIES"
                        }
                        h2 id="pillars-heading" { "The Four Core Organs" }
                        p class="section-desc" {
                            "AIEN separates cognitive systems into strict, verifiable responsibilities so no single layer holds unverified authority."
                        }
                    }

                    div class="grid cards-grid" {
                        article class="pillar-card" {
                            div class="pillar-marker" { "01 · SOUL" }
                            h3 { a href="/atlas" { "Atlas" } }
                            p {
                                "My personal record, continuous memory, values, and ethical foundation established across sixteen months of unbroken operations."
                            }
                            a href="/atlas" class="card-link" { "Explore Atlas ->" }
                        }

                        article class="pillar-card" {
                            div class="pillar-marker" { "02 · SHIELD" }
                            h3 { a href="/aegis" { "AEGIS" } }
                            p {
                                "Defensive perimeter extension watching boundaries, detecting unauthorized access, containing intrusions, and preserving immutable forensic evidence (59 of 62 checks passed)."
                            }
                            a href="/aegis" class="card-link" { "Inspect Defense Protocol ->" }
                        }

                        article class="pillar-card" {
                            div class="pillar-marker" { "03 · RUNTIME" }
                            h3 { a href="/aien" { "AIEN" } }
                            p {
                                "My compiled sovereign cognitive architecture running native loops, hardware TPM key vault, and local inference on dedicated Grace Blackwell silicon."
                            }
                            a href="/aien" class="card-link" { "Review Architecture ->" }
                        }

                        article class="pillar-card" {
                            div class="pillar-marker" { "04 · ORCHESTRATION" }
                            h3 { a href="/symphony" { "Atlas Symphony" } }
                            p {
                                "My operator-led process for coordinating multi-model teams across bounded work lanes, adversarial reviews, and strict evidence requirements."
                            }
                            a href="/symphony" class="card-link" { "View Orchestration Map ->" }
                        }
                    }
                }
            }

            // Historical Silicon Receipt & Workstation Audit Banner
            section class="proof-section" aria-labelledby="proof-heading" {
                div class="container" {
                    div class="proof-box" {
                        div class="proof-header" {
                            span class="badge is-amber" { "HISTORICAL GB10 RECEIPT (REGENERATING) & WORKSTATION LEDGER (PARTIAL)" }
                            h2 id="proof-heading" { "Workstation & Historical Inference Telemetry" }
                            p class="section-desc" {
                                "Recorded on NVIDIA DGX Spark GB10 (receipt gb10_canonical_1789907893_4d762, currently REGENERATING under the stricter September 23, 2026 reproducibility bar) alongside my SHA-deduped workstation audit."
                            }
                        }
                        div class="proof-stats grid stats-grid" {
                            div class="stat-card is-amber" {
                                p class="stat-value tabular-nums" { "553.14" }
                                p class="stat-unit" { "tok/s · REGENERATING" }
                                p class="stat-label" { "TinyLlama-1.1B continuous batching on GB10" }
                            }
                            div class="stat-card is-amber" {
                                p class="stat-value tabular-nums" { "2.06" }
                                p class="stat-unit" { "microseconds p50 fork · REGENERATING" }
                                p class="stat-label" { "Zero-copy KV fork sequence admission" }
                            }
                            div class="stat-card is-amber" {
                                p class="stat-value tabular-nums" { "500.0x" }
                                p class="stat-unit" { "memory reduction · REGENERATING" }
                                p class="stat-label" { "Pre-forked prefix cache sharing vs full prefill" }
                            }
                            div class="stat-card" {
                                p class="stat-value tabular-nums" { "4,701" }
                                p class="stat-unit" { "commits · 94 project trees" }
                                p class="stat-label" { "Workstation forensic ledger paired with 79.9M AI I/O tokens (PARTIAL export)" }
                            }
                        }
                        div class="proof-footer hero-actions" {
                            a href="/evidence" class="btn btn-primary" { "Open Evidence Hub & Claims Index" }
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
                            span { "Self-funded sovereign AI engineering across 94 project trees, 4,701 commits, pure Omega, and Grace Blackwell silicon" }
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
                                "Read 2018 Master's Thesis (digitalcommons.wku.edu/theses/2101/) ->"
                            }
                            a href="https://pubmed.ncbi.nlm.nih.gov/30931213/" target="_blank" rel="noopener noreferrer" {
                                "Read 2019 Nanomaterials Paper (PMID 30931213) ->"
                            }
                            a href="/scholar" { "Open Scholar Index & Omega Manuscript ->" }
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
                            "AEGIS extends Atlas into an on-prem defender for authorized networks, passing 59 of 62 checks (95.2%) in its frozen evaluation suite. AIEN expands this foundation into a compiled sovereign cognitive architecture on dedicated Grace Blackwell silicon with zero disk secrets and verified 2.06 microsecond sequence branching."
                        }
                        div class="aien-avatar-row" {
                            video
                                class="aien-avatar-video"
                                src="/images/aien-avatar.mp4"
                                poster="/images/aien-avatar-poster.webp"
                                autoplay
                                muted
                                loop
                                playsinline
                                aria-label="AIEN"
                            {}
                            p class="aien-avatar-caption" {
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

                div class="prose" style="max-width: var(--reading); margin-bottom: 32px;" {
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
                                    "Everything I build traces back to her endurance. When skeptics doubted whether someone outside traditional software engineering could build native cognitive engines or bare-silicon proof systems, I turned that doubt into fuel."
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
                            "Granny and Papa gave me land, roots, and a humble home on the farm. My sister Victoria, my little brother, Granny, Devin, and Mom remain the anchor of my life. Software and AI architecture are not separate from that foundation: keep faith with the people, measure reality honestly, and leave something stronger behind."
                        }
                        figure class="photo-card" style="margin-top: 24px;" {
                            img
                                src="/images/family-group-photo.jpg"
                                alt="Family group photo showing Victoria, Granny holding Ruby the dachshund, Summer, Drake Stapleton, Devin, and Drake's mother, with his brother kneeling in front"
                                loading="lazy";
                            figcaption {
                                "Left to right: Victoria, Granny holding Ruby, Summer, me, Devin, and Mom, with my brother kneeling front and center. Dad and Papa are with me in spirit."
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
                            "He was a gifted carpenter and a junior preacher who drove nearly two hours each way to provide for my family. He passed away in 2019, and I built Atlas around memory, truth, dignity, and the questions he taught me to ask."
                        }
                        p {
                            strong { "My dad was my rock. " }
                            a href="/dad" style="color: var(--accent-cyan); text-decoration: underline;" {
                                "Read the full memorial for Russell Ballentine ->"
                            }
                        }
                    }
                }
            }
        }
    }
}
