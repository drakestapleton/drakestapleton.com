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
                marker id="fw-arrow-gold" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#f5b041" {}
                }
                marker id="fw-arrow-sage" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#6ec69b" {}
                }
                marker id="fw-arrow-copper" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#e08b4f" {}
                }
            }

            // Rung 01
            rect x="14" y="18" width="234" height="92" rx="8" fill="#171d2c" stroke="#f5b041" stroke-width="1.6" {}
            circle cx="226" cy="36" r="4" fill="#6ec69b" {}
            text x="30" y="42" fill="#f5b041" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 01 · OMSC01" }
            text x="30" y="68" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Verifiable-Reward RSI" }
            text x="30" y="92" fill="#d5cbb8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "633 .omp · E=0 / E>0" }

            // Connector 1 -> 2
            line x1="248" y1="64" x2="282" y2="64" stroke="#f5b041" stroke-width="1.8" marker-end="url(#fw-arrow-gold)" {}

            // Rung 02
            rect x="288" y="18" width="234" height="92" rx="8" fill="#171d2c" stroke="#6ec69b" stroke-width="1.6" {}
            circle cx="500" cy="36" r="4" fill="#6ec69b" {}
            text x="304" y="42" fill="#6ec69b" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 02 · OMBN01" }
            text x="304" y="68" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Capsule Bounty Collider" }
            text x="304" y="92" fill="#d5cbb8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "K_6 mesh · rc=61 · 409" }

            // Connector 2 -> 3
            line x1="522" y1="64" x2="556" y2="64" stroke="#6ec69b" stroke-width="1.8" marker-end="url(#fw-arrow-sage)" {}

            // Rung 03
            rect x="562" y="18" width="234" height="92" rx="8" fill="#171d2c" stroke="#e08b4f" stroke-width="1.6" {}
            circle cx="774" cy="36" r="4" fill="#e08b4f" {}
            text x="578" y="42" fill="#e08b4f" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 03 · OMAP01" }
            text x="578" y="68" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Cyber-Physical Reflex" }
            text x="578" y="92" fill="#d5cbb8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "991.23 TF · 5.8 µs p50" }

            // Connector 3 -> 4
            line x1="796" y1="64" x2="830" y2="64" stroke="#e08b4f" stroke-width="1.8" marker-end="url(#fw-arrow-copper)" {}

            // Rung 04
            rect x="836" y="18" width="230" height="92" rx="8" fill="#171d2c" stroke="#d4b483" stroke-width="1.6" {}
            circle cx="1044" cy="36" r="4" fill="#6ec69b" {}
            text x="852" y="42" fill="#d4b483" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 04 · ORESSD01" }
            text x="852" y="68" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="15" font-weight="700" { "Silicon Co-Design" }
            text x="852" y="92" fill="#d5cbb8" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" { "< 4 KiB · chips.tsv · INV-9" }

            // Closed-loop feedback path
            path
                d="M 951 110 V 144 H 131 V 116"
                fill="none"
                stroke="#f5b041"
                stroke-width="1.5"
                stroke-dasharray="6 5"
                marker-end="url(#fw-arrow-gold)" {}

            rect x="242" y="132" width="596" height="24" rx="4" fill="#0a0d14" stroke="#293246" stroke-width="1" {}
            text
                x="540"
                y="148"
                text-anchor="middle"
                fill="#6ec69b"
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
                marker id="fw-m-gold" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#f5b041" {}
                }
                marker id="fw-m-sage" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#6ec69b" {}
                }
                marker id="fw-m-copper" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto" {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="#e08b4f" {}
                }
            }
            // Rung 01
            rect x="12" y="10" width="292" height="76" rx="8" fill="#171d2c" stroke="#f5b041" stroke-width="1.6" {}
            text x="26" y="31" fill="#f5b041" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 01 · OMSC01 -> OLLMSP01/02" }
            text x="26" y="53" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Verifiable-Reward RSI" }
            text x="26" y="73" fill="#d5cbb8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "633 .omp · E=0 / E>0" }
            line x1="158" y1="86" x2="158" y2="108" stroke="#f5b041" stroke-width="1.8" marker-end="url(#fw-m-gold)" {}

            // Rung 02
            rect x="12" y="112" width="292" height="76" rx="8" fill="#171d2c" stroke="#6ec69b" stroke-width="1.6" {}
            text x="26" y="133" fill="#6ec69b" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 02 · OMBN01 / DROID-NET" }
            text x="26" y="155" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Capsule Bounty Collider" }
            text x="26" y="175" fill="#d5cbb8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "K_6 mesh · rc=61 · replay -> 409" }
            line x1="158" y1="188" x2="158" y2="210" stroke="#6ec69b" stroke-width="1.8" marker-end="url(#fw-m-sage)" {}

            // Rung 03
            rect x="12" y="214" width="292" height="76" rx="8" fill="#171d2c" stroke="#e08b4f" stroke-width="1.6" {}
            text x="26" y="235" fill="#e08b4f" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 03 · OMAP01 APPLIANCE" }
            text x="26" y="257" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Cyber-Physical Reflex" }
            text x="26" y="277" fill="#d5cbb8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "991.23 TF · 5.8 µs p50 · INV-1..9" }
            line x1="158" y1="290" x2="158" y2="312" stroke="#e08b4f" stroke-width="1.8" marker-end="url(#fw-m-copper)" {}

            // Rung 04
            rect x="12" y="316" width="292" height="76" rx="8" fill="#171d2c" stroke="#d4b483" stroke-width="1.6" {}
            text x="26" y="337" fill="#d4b483" font-family="ui-monospace, Menlo, monospace" font-size="10.5" font-weight="700" { "RUNG 04 · ORESSD01 < 4 KiB SEED" }
            text x="26" y="359" fill="#f6f0e4" font-family="Inter, ui-sans-serif, system-ui, sans-serif" font-size="14.5" font-weight="700" { "Silicon Co-Design" }
            text x="26" y="379" fill="#d5cbb8" font-family="ui-monospace, Menlo, monospace" font-size="10.5" { "omc_stage1==stage2 · chips.tsv · INV-9" }

            // Vertical return loop on right rail
            path d="M 304 354 H 324 V 48 H 308" fill="none" stroke="#f5b041" stroke-width="1.6" stroke-dasharray="5 4" marker-end="url(#fw-m-gold)" {}
            rect x="12" y="404" width="316" height="24" rx="4" fill="#0a0d14" stroke="#293246" stroke-width="1" {}
            text x="170" y="420" text-anchor="middle" fill="#6ec69b" font-family="ui-monospace, Menlo, monospace" font-size="9.5" font-weight="700" { "VERIFIED .OMP + KILLED NEG_CTRL_* -> NEXT EPOCH" }
        }
    }
}

fn render_prove_it_and_teardown() -> Markup {
    html! {
        section class="undeniable-section" id="prove-it" aria-labelledby="prove-it-heading" {
            div class="undeniable-shell" {
                div class="section-header" {
                    p class="eyebrow" {
                        span class="eyebrow-dot" aria-hidden="true" {}
                        "ACT III · MIDNIGHT IN THE BASEMENT · VERIFY IT YOURSELF IN 60 SECONDS"
                    }
                    h2 id="prove-it-heading" {
                        "From 383 Bytes to Post-CUDA Supercomputing: One Command, Four Proofs."
                    }
                    p class="section-desc" {
                        "Do not trust screenshots or custom acronyms. Run one POSIX shell script on Linux or macOS with zero C compiler, zero Python, and zero CUDA installed to cold-boot the compiler from 408 hand-written bytes, verify 94/94 killed binary IR mutants plus a brand-new LABS N=324 math world record (E=6794 vs Dimitrov 2022 E=6830), audit 27/27 zero-spill Blackwell GPU kernels and the 233.86 MHz FPGA netlist, and cryptographically check my live 5-continent STARK proof and 72-hour soak chain (13 seconds verified on ARM64 Linux)."
                    }
                }

                // One-Command 60-Second Proof Box
                div class="prove-cmd-card" {
                    div class="prove-cmd-head" {
                        span class="prove-cmd-badge" { "60-SECOND LAPTOP PROOF (POSIX SH)" }
                        div class="prove-cmd-links" {
                            button type="button" class="fwz-btn" data-copy-target="prove-it-cmd" { "Copy Command" }
                            a href="/prove_it.sh" class="prove-link" { "Download prove_it.sh" }
                            a href="/live-soak.json" class="prove-link" { "Raw live-soak.json" }
                            a href="https://zenodo.org/records/25069959" target="_blank" rel="noopener noreferrer" class="prove-link" { "Zenodo 10.5281/zenodo.25069959" }
                        }
                    }
                    pre class="prove-cmd-pre" {
                        code id="prove-it-cmd" { "curl -fsSL https://drakestapleton.com/prove_it.sh | sh" }
                    }
                    div class="prove-steps-grid" {
                        div class="prove-step" {
                            span class="prove-step-num" { "01" }
                            strong { "Cold-Boot Seed" }
                            p { "Rebuilds the self-hosted compiler from 408 bytes (383 B ORESSD01 seed) and verifies stage1 == stage2 == stage3." }
                        }
                        div class="prove-step" {
                            span class="prove-step-num" { "02" }
                            strong { "Lean 4 + 94/94 Mutants + N=324" }
                            p { "Verifies 94/94 killed binary IR mutants, 1-bit tamper rc=61, and LABS N=324 world record in 0.20 ms (4.3 KB binary, 0-axiom Lean 4)." }
                        }
                        div class="prove-step" {
                            span class="prove-step-num" { "03" }
                            strong { "27/27 Zero-Spill B200 + FPGA" }
                            p { "Audits 8/8 Blackwell sm_100a kernel compilers (0 spills, 79 Lean 4 proofs) plus the 233.86 MHz ECP5-85F FPGA netlist." }
                        }
                        div class="prove-step" {
                            span class="prove-step-num" { "04" }
                            strong { "Live STARK + 72h Chaos Chain" }
                            p { "Verifies the 410,432 B 5-continent Goldilocks FRI STARK (1-bit tamper -> rc=61) and active 72-hour Spark soak Merkle root." }
                        }
                    }
                }

                // Live 72-Hour Soak Counter Strip
                div class="soak-live-strip" id="soak-live-strip" aria-live="polite" {
                    div class="soak-live-title" {
                        span class="soak-dot" aria-hidden="true" {}
                        strong { "LIVE 72-HOUR CHAOS SOAK (DGX SPARK ZERO-NVIDIA-DRIVER VFIO)" }
                        span class="soak-status-pill" id="soak-status" { "RUNNING · NOMINAL" }
                    }
                    div class="soak-metrics-row tabular-nums" {
                        div class="soak-metric" {
                            span class="soak-k" { "ELAPSED" }
                            strong id="soak-elapsed" { "6.62h / 72h" }
                        }
                        div class="soak-metric" {
                            span class="soak-k" { "TICKS" }
                            strong id="soak-ticks" { "80" }
                        }
                        div class="soak-metric" {
                            span class="soak-k" { "MESH DOWN" }
                            strong id="soak-down" { "0/6" }
                        }
                        div class="soak-metric" {
                            span class="soak-k" { "ALERTS / XIDS / NV.KO" }
                            strong id="soak-faults" { "0 / 0 / 0" }
                        }
                        div class="soak-metric soak-metric-wide" {
                            span class="soak-k" { "LIVE MERKLE ROOT" }
                            code id="soak-root" { "609b3c1982f0668f...468c1ecd" }
                        }
                    }
                    div class="soak-progress-track" role="progressbar" aria-label="72-hour soak completion" aria-valuemin="0" aria-valuemax="100" aria-valuenow="9" {
                        div class="soak-progress-fill" id="soak-bar" style="width: 9.19%" {}
                    }
                }

                // 3 Visual Teardown Charts (Plain-English Headlines, Verified Numbers Only)
                div class="teardown-grid" {
                    article class="teardown-card" {
                        p class="teardown-kicker" { "CHART 01 · LIVE NVIDIA B200 SXM (COLD L2, 0 C++/CUDA, 0 SPILLS)" }
                        h3 { "Beats NVIDIA CUB and GPU MODE #1, Ties cuBLAS to 30 Nanoseconds" }
                        p class="teardown-note" { "All 8 kernels generated directly from Pure Seeded Omega with 79 Lean 4 proofs and 0 register spills across 27/27 Blackwell entries (omega-kernel-forge 0f4c8f0)." }
                        div class="chart-bars" {
                            div class="chart-row" {
                                div class="chart-label" {
                                    strong { "conv2d (256x256, K=32)" }
                                    span class="chart-delta is-win" { "-20.1% faster vs #1 (3.81e-6 vs FP64)" }
                                }
                                div class="chart-bar-pair" {
                                    div class="cbar cbar-omega" style="width: 79.9%" { "Omega: 1,452 us" }
                                    div class="cbar cbar-base" style="width: 100%" { "GPU MODE #1: 1,818 us" }
                                }
                            }
                            div class="chart-row" {
                                div class="chart-label" {
                                    strong { "prefixsum (268M f32)" }
                                    span class="chart-delta is-win" { "-23.9% faster vs CUB / PyTorch" }
                                }
                                div class="chart-bar-pair" {
                                    div class="cbar cbar-omega" style="width: 76.1%" { "Omega: 489.5 us" }
                                    div class="cbar cbar-base" style="width: 100%" { "torch.cumsum / CUB: 643.1 us" }
                                }
                            }
                            div class="chart-row" {
                                div class="chart-label" {
                                    strong { "radix sort (100M f32)" }
                                    span class="chart-delta is-win" { "-15.6% faster vs CUB / PyTorch" }
                                }
                                div class="chart-bar-pair" {
                                    div class="cbar cbar-omega" style="width: 84.4%" { "Omega: 3,339 us" }
                                    div class="cbar cbar-base" style="width: 100%" { "torch.sort / CUB: 3,955 us" }
                                }
                            }
                            div class="chart-row" {
                                div class="chart-label" {
                                    strong { "matmul (4096x4096x4096)" }
                                    span class="chart-delta is-tie" { "Ties cuBLAS within 30 ns" }
                                }
                                div class="chart-bar-pair" {
                                    div class="cbar cbar-omega" style="width: 100%" { "Omega tcgen05_2sm: 90.14 us" }
                                    div class="cbar cbar-base" style="width: 100%" { "NVIDIA cuBLAS: 90.11 us" }
                                }
                            }
                            div class="chart-row" {
                                div class="chart-label" {
                                    strong { "vectoradd (streaming 256b)" }
                                    span class="chart-delta is-win" { "Beats PyTorch baseline" }
                                }
                                div class="chart-bar-pair" {
                                    div class="cbar cbar-omega" style="width: 99.2%" { "Omega: 235.6 us" }
                                    div class="cbar cbar-base" style="width: 100%" { "torch.add: 237.3 us" }
                                }
                            }
                        }
                    }

                    article class="teardown-card" {
                        p class="teardown-kicker" { "CHART 02 · ONE WORKLOAD, MULTI-SILICON, ONE IDENTICAL ZK-STARK" }
                        h3 { "Bit-Exact 410,432-Byte Post-Quantum Proof Across Architectures" }
                        p class="teardown-note" { "Same Goldilocks F_p2 FRI STARK proof digest (bd98b0db...76c7fdd) verified across ARM64 and x86_64 with 0/4096 mismatches and 1-bit tamper rejected rc=61 before decryption." }
                        div class="silicon-matrix" {
                            div class="sil-row is-pass" {
                                div class="sil-head" {
                                    strong { "NVIDIA GB10 ARM64 (DGX Spark)" }
                                    span class="sil-badge is-pass" { "VERIFIED LIVE" }
                                }
                                p { "Zero nvidia.ko (vfio-pci), 998.52 TFLOP/s on 48 SMs, XID=0, STARK bd98b0db...76c7fdd exact." }
                            }
                            div class="sil-row is-pass" {
                                div class="sil-head" {
                                    strong { "NVIDIA B200 SXM x86_64 (183 GB HBM3e)" }
                                    span class="sil-badge is-pass" { "VERIFIED LIVE" }
                                }
                                p { "8/8 GPU MODE v3 tracks verified cold-L2, 27/27 zero-spill CUBINs, 79 Lean 4 proofs." }
                            }
                            div class="sil-row is-pass" {
                                div class="sil-head" {
                                    strong { "7 Cloud x86_64 Regions (5 Continents) + Pi 5 ARM64" }
                                    span class="sil-badge is-pass" { "VERIFIED LIVE" }
                                }
                                p { "8/8 nodes bit-identical 410,432 B STARK proof (bd98b0db...76c7fdd) + 16/16 offline Ed25519 receipts." }
                            }
                            div class="sil-row is-pending" {
                                div class="sil-head" {
                                    strong { "AMD Instinct MI325X CDNA3 (gfx942, 256 GB)" }
                                    span class="sil-badge is-pending" { "NOT_RUN (QUOTA)" }
                                }
                                p { "5.0 KB pure-OM-2 verifier (ver_3001_amd_cdna3.om) and pinned bounty 3001 staged; live AMD run queued pending DigitalOcean GPU quota." }
                            }
                        }
                    }

                    article class="teardown-card" {
                        p class="teardown-kicker" { "CHART 03 · ENTIRE STACK FOOTPRINT VS GIGABYTES OF STANDARD BLOAT" }
                        h3 { "Kilobytes of Verified Machine Code Instead of 12 GB Containers" }
                        p class="teardown-note" { "Static binaries compiled with zero C, zero libc, zero Python, and zero Docker runtime, paired with a brand-new LABS N=324 world record verified in 0.20 ms." }
                        div class="footprint-list tabular-nums" {
                            div class="fp-row" {
                                span class="fp-name" { "Cold-boot compiler seed (seed0 / ORESSD01)" }
                                div class="fp-bar-wrap" { div class="fp-bar" style="width: 2%" {} }
                                strong class="fp-sz" { "383 B / 408 B" }
                            }
                            div class="fp-row" {
                                span class="fp-name" { "LABS N=324 world-record verifier (0.20 ms)" }
                                div class="fp-bar-wrap" { div class="fp-bar" style="width: 6%" {} }
                                strong class="fp-sz" { "4.3 KB" }
                            }
                            div class="fp-row" {
                                span class="fp-name" { "Trans-Atlantic 6-VM WAN router (100 KB RAM)" }
                                div class="fp-bar-wrap" { div class="fp-bar" style="width: 14%" {} }
                                strong class="fp-sz" { "34 KB" }
                            }
                            div class="fp-row" {
                                span class="fp-name" { "IR-to-Lean + binary mutant engine (omega-proc)" }
                                div class="fp-bar-wrap" { div class="fp-bar" style="width: 24%" {} }
                                strong class="fp-sz" { "186 KB" }
                            }
                            div class="fp-row" {
                                span class="fp-name" { "233.86 MHz ECP5-85F FPGA bitstream (USB flash NOT_RUN)" }
                                div class="fp-bar-wrap" { div class="fp-bar" style="width: 30%" {} }
                                strong class="fp-sz" { "302 KB" }
                            }
                            div class="fp-row" {
                                span class="fp-name" { "Autonomous coding agent (q36-chat + verify_omrc)" }
                                div class="fp-bar-wrap" { div class="fp-bar" style="width: 38%" {} }
                                strong class="fp-sz" { "640 KB" }
                            }
                            div class="fp-row is-bloat" {
                                span class="fp-name" { "Typical PyTorch + CUDA + cuDNN + Docker image" }
                                div class="fp-bar-wrap" { div class="fp-bar is-bloat" style="width: 100%" {} }
                                strong class="fp-sz" { "~12,000,000 KB (12 GB)" }
                            }
                        }
                    }
                }
            }
        }
        script {
            (maud::PreEscaped(r#"(function(){
  fetch('/live-soak.json', {cache:'no-store'}).then(function(r){ return r.ok ? r.json() : null; }).then(function(d){
    if(!d) return;
    var s = document.getElementById('soak-status');
    var e = document.getElementById('soak-elapsed');
    var t = document.getElementById('soak-ticks');
    var dn = document.getElementById('soak-down');
    var f = document.getElementById('soak-faults');
    var r = document.getElementById('soak-root');
    var b = document.getElementById('soak-bar');
    if(s) s.textContent = (d.status || 'RUNNING') + ' · ' + (d.mode || 'NOMINAL');
    if(e) e.textContent = d.elapsed_hours + 'h / ' + d.target_hours + 'h';
    if(t) t.textContent = String(d.ticks);
    if(dn) dn.textContent = String(d.down_nodes);
    if(f) f.textContent = d.alerts_emitted + ' / ' + d.xid_delta + ' / ' + d.nvidia_mods;
    if(r && d.merkle_root) r.textContent = d.merkle_root.slice(0,16) + '...' + d.merkle_root.slice(-8);
    if(b) {
      var pct = Math.min(100, Math.max(1, d.progress_pct || 1));
      b.style.width = pct + '%';
      if(b.parentElement) b.parentElement.setAttribute('aria-valuenow', String(Math.round(pct)));
    }
  }).catch(function(){});
})();"#))
        }
    }
}

pub fn render_home_page() -> Markup {
    html! {
        div class="home-page" {
            // =========================================================================
            // ACT 0: CELESTIAL ROAD & PAPA'S STREETLIGHT (Full-Bleed Starry Night)
            // =========================================================================
            section
                class="act-celestial-road"
                id="red-tuttle"
                data-light-boost="0"
                data-light-step="0"
                aria-labelledby="hero-heading"
            {
                // Full-bleed nocturnal recreation artwork of Red Tuttle Rd behind living atmospheric canvas
                img
                    src="/images/red-tuttle-rd.jpg"
                    alt="Nocturnal recreation of Red Tuttle Rd in Tennessee under the Milky Way, full Moon, and Papa's warm amber streetlight"
                    class="red-tuttle-photo"
                    decoding="async"
                    fetchpriority="high";
                canvas
                    id="red-tuttle-sky"
                    class="red-tuttle-sky-canvas"
                    aria-hidden="true"
                {}
                div class="celestial-scrim" aria-hidden="true" {}
                button
                    type="button"
                    id="papa-lamp-hit"
                    class="papa-lamp-hit"
                    aria-label="Click Papa's streetlight to switch the light and cycle reflections"
                {}

                div class="celestial-inner hero-inner" {
                    div class="celestial-grid hero-human-grid" {
                        div class="celestial-copy hero-human-copy" {
                            p class="eyebrow hero-eyebrow-warm" {
                                span class="eyebrow-dot is-warm" aria-hidden="true" {}
                                "RED TUTTLE RD, TENNESSEE · UNDER PAPA'S STREETLIGHT"
                            }
                            h1 id="hero-heading" class="hero-title" {
                                "Michael Drake Ballentine (Stapleton)"
                                span class="hero-title-accent is-warm" {
                                    "My Adventure from Red Tuttle Rd to the Moon and Back."
                                }
                            }
                            p class="hero-lead" {
                                "I am a stubborn truth-seeker and a curious, slightly mischievous country kid from Red Tuttle Rd, a dark farmtown road in Tennessee, wired with autism and ADHD to ask the forbidden \"why?\" nobody else wants to ask and poke the box until it breaks. Allergic to fake authority and hidden walls, I dig until my shovel hits bedrock truth: \"love you to the moon and back\" is our family saying, and this open notebook shares the people who raised me, the work I do, and the machines I build."
                            }

                            div class="papa-light-card" {
                                div class="papa-light-controls" {
                                    button
                                        type="button"
                                        id="papa-light-toggle"
                                        class="papa-light-toggle"
                                        data-papa-light="0"
                                        aria-controls="papa-light-note"
                                    {
                                        span class="papa-pull-chain" aria-hidden="true" {}
                                        span class="papa-toggle-label" data-papa-label="" { "Pull Papa's Switch" }
                                        span class="papa-toggle-count" data-papa-count="" { "1 / 4" }
                                    }
                                    span class="papa-light-hint" { "or tap the lamp to poke the box" }
                                }
                                p id="papa-light-note" class="papa-light-note" aria-live="polite" {
                                    "Papa paid out of his own pocket to put a streetlight on Red Tuttle Rd so his grandsons would be safe walking in the dark. Real care does not make speeches about safety. It turns a light on so you can see the road yourself."
                                }
                            }

                            div class="hero-actions" {
                                a href="#golden-hour" class="btn btn-primary is-warm" { "Watch Dawn Break ->" }
                                a href="#wku" class="btn btn-secondary" { "Climb the Hill (WKU)" }
                                a href="#flywheel" class="btn btn-secondary" { "Interactive System Map" }
                                a href="#prove-it" class="btn btn-secondary" { "Verify in 60 Seconds" }
                                a href="https://x.com/drakestapleton" target="_blank" rel="me noopener noreferrer" class="btn btn-secondary btn-x-inline" aria-label="Reach me on X (@drakestapleton)" {
                                    svg class="nav-x-mark" width="13" height="13" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" focusable="false" {
                                        path d="M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z" {}
                                    }
                                    "Reach me on X"
                                }
                            }

                            div class="zero-ask-strip" role="note" aria-label="Zero-ask pledge" {
                                span {
                                    strong { "Nothing for sale: " }
                                    "No login, no email wall, no waitlist, no cookies, and no trackers."
                                }
                                span class="zero-ask-pill" { "CHECK DEVTOOLS -> NETWORK" }
                            }
                        }
                    }

                    div class="celestial-dawn-cue" {
                        a href="#golden-hour" class="dawn-scroll-cue" {
                            span { "Scroll into sunrise" }
                            span class="dawn-scroll-arrow" aria-hidden="true" { "↓" }
                        }
                    }
                }
            }

            // =========================================================================
            // ACT 0 (PART 2): GOLDEN HOUR ON THE PORCH · EARLY LIFE THROUGH 2012
            // =========================================================================
            section
                class="act-golden-hour home-chapter"
                id="golden-hour"
                aria-labelledby="life-heading"
            {
                div class="page-boundary" {
                    header class="section-lead" {
                        p class="portrait-index" { "ACT 0 · EARLY LIFE & GOLDEN HOUR ON THE PORCH (THROUGH 2012)" }
                        div {
                            h2 id="life-heading" { "The people who lit the road before any silicon." }
                            p {
                                "I survived a childhood that taught me to hide, and became a man who lives in the open. I started average, wanted excellence, and learned to outwork the distance between the two. Everything I build begins right here on this porch on Red Tuttle Rd, with the family who carried me from early childhood through high school graduation in 2012."
                            }
                        }
                    }

                    div class="prose golden-voice-lead" {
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
                                        "Mom has been my warrior, my best friend, and my hero. She fought to bring my brother and me to safety, went back to high school in her forties, finished what life interrupted, and earned her GED. I watched her cross that stage, and she stood beside me at high school graduation in 2012 and again at Western Kentucky University in May 2016."
                                    }
                                    p {
                                        "Everything I build traces back to her endurance. When skeptics doubted whether a country kid outside traditional software engineering could build native cognitive engines or bare-silicon proof systems, I turned that doubt into fuel."
                                    }
                                }
                                div class="mom-story-gallery" {
                                    figure class="photo-card primary" {
                                        img
                                            src="/images/mom-graduation-ceremony.jpg"
                                            alt="Michael Drake Stapleton's mother wearing her graduation gown at her GED ceremony"
                                            loading="eager";
                                        figcaption {
                                            "Mom at her GED graduation, finishing what life interrupted."
                                        }
                                    }
                                    figure class="photo-card secondary" {
                                        img
                                            src="/images/ballentine-family-2007.jpg"
                                            alt="Mom, Dad Russell Ballentine, young Michael Drake, and his brother in front of the Christmas tree in November 2007"
                                            decoding="async";
                                        figcaption {
                                            "November 2007 by the Christmas tree, days before Ballentine Day (December 3, 2007)."
                                        }
                                    }
                                }
                            }
                        }

                        article class="family-story" {
                            p class="chapter-tag" { "Red Tuttle Rd · Love You to the Moon and Back" }
                            h3 { "The family who formed me." }
                            p {
                                "Granny and Papa gave me land, roots, and a humble home on the farm along Red Tuttle Rd. Papa put a streetlight up on that dark country road out of his own pocket so his grandsons could walk safely at night, and \"love you to the moon and back\" became the words my family still lives by. My sister Victoria, my little brother, Granny, Devin, and Mom remain the anchor of my life. Software and engineering are not separate from that foundation: keep faith with the people, measure reality honestly, and leave something stronger behind."
                            }
                            div class="family-keepsake-grid" {
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/granny-and-papa.jpg"
                                        alt="Granny and Papa smiling together"
                                        decoding="async";
                                    figcaption {
                                        "Granny and Papa together."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/papa-red-grad-cap-2012.jpg"
                                        alt="Papa in his denim overalls sitting on the porch wearing Michael Drake's red 2012 high school graduation cap"
                                        decoding="async";
                                    figcaption {
                                        "May 2012: Papa in his overalls on the porch wearing my red graduation cap."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/granny-and-boys-easter.jpg"
                                        alt="Granny, Michael Drake Stapleton in his WKU shirt, and his brother on the porch steps on Easter 2016"
                                        decoding="async";
                                    figcaption {
                                        "Easter 2016 on the porch steps with Granny and my brother."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/red-tuttle-thanksgiving.jpg"
                                        alt="Michael Drake Stapleton, Mom, and Summer at home on Red Tuttle Rd on Thanksgiving 2016"
                                        decoding="async";
                                    figcaption {
                                        "Thanksgiving 2016 at home on Red Tuttle Rd with Mom and Summer."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/family-monopoly-christmas-2016.jpg"
                                        alt="Christmas morning Monopoly around the table with brother, Summer laughing, Michael Drake in his WKU Big Red shirt, and Dad Russell Ballentine"
                                        decoding="async";
                                    figcaption {
                                        "Christmas 2016: Monopoly around the table with Dad, my brother, and Summer beside the tree."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/little-league-baseball.jpg"
                                        alt="Young Michael Drake grinning with a missing front tooth and his little-league baseball bat over his shoulder"
                                        decoding="async";
                                    figcaption {
                                        "Little league days: missing front tooth and baseball bat over my shoulder."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/papa-porch-bunny-ears.jpg"
                                        alt="Papa in his denim overalls sitting on the wooden porch steps playfully giving little Summer bunny ears"
                                        decoding="async";
                                    figcaption {
                                        "Papa in his overalls on the porch steps, playfully giving little Summer bunny ears."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/dog-red-grad-cap-papa-2012.jpg"
                                        alt="Family brown dog happily wearing Michael Drake's red 2012 high school graduation cap on the porch while Papa watches from the bench in overalls"
                                        decoding="async";
                                    figcaption {
                                        "May 19, 2012: our dog stole my red graduation cap on the porch while Papa watched in his overalls."
                                    }
                                }
                                figure class="photo-card family-keepsake-card" {
                                    img
                                        src="/images/mom-ged-drake-cap-2016.jpg"
                                        alt="Mom in her blue GED graduation gown smiling beside Michael Drake in a bow tie playfully wearing her graduation cap in May 2016"
                                        decoding="async";
                                    figcaption {
                                        "May 5, 2016 at Mom's GED graduation: Mom in her blue gown beside me playfully wearing her cap, nine days before my WKU graduation."
                                    }
                                }
                            }
                        }

                        article class="family-story dad-story" {
                            p class="chapter-tag" { "Ballentine Day · December 3, 2007" }
                            h3 {
                                (render_his_words("Dad keeps meeting me at the next door.", false))
                            }
                            figure class="photo-card dad-portrait-card" {
                                img
                                    src="/images/dad-and-drake.jpg"
                                    alt="Michael Drake Stapleton in his WKU shirt laughing with his dad Russell Ballentine wearing a Santa beard at Christmas 2012"
                                    decoding="async";
                                figcaption {
                                    "December 2012: laughing with Dad at Christmas, my rock, steady through every storm."
                                }
                            }
                            p {
                                "My dad was Russell Ballentine. He welcomed two terrified boys with patience, dignity, and an open heart, and on December 3, 2007 he officially adopted my brother and me in court. Every degree and scientific paper from my WKU years carries his surname."
                            }
                            p {
                                "He was a gifted carpenter and a junior preacher who drove nearly two hours each way to provide for my family. He passed away in 2019, and I built Atlas around memory, truth, dignity, and the questions he taught me to ask."
                            }
                            p {
                                strong { "My dad was my rock. " }
                                a href="/dad" class="dad-memorial-link" {
                                    "Read the full memorial & photos for Russell Ballentine ->"
                                }
                            }
                        }

                        article class="family-story hs-grad-story" {
                            p class="chapter-tag" { "Class of 2012 · Closing Act 0 · Westmoreland High School" }
                            h3 { "Red robe in the yard on Red Tuttle Rd, ready to climb the Hill." }
                            p {
                                "Football, honors classes, autism, and ADHD made every high school result hard-earned, finishing with a 3.92 GPA in May 2012. Standing in the green yard on Red Tuttle Rd in my red graduation robe with Mom, Dad, Summer, Granny, and Papa closed my early-life chapter and opened the road north to Western Kentucky University."
                            }
                            div class="hs-grad-triptych" {
                                figure class="photo-card hs-grad-card is-portrait" {
                                    img
                                        src="/images/hs-red-robe-portrait-2012.jpg"
                                        alt="Younger Michael Drake smiling in his red 2012 high school graduation cap and gown holding a sign reading THE GRAD"
                                        decoding="async";
                                    figcaption {
                                        "Class of 2012: younger me in my red high school graduation cap and gown."
                                    }
                                }
                                figure class="photo-card hs-grad-card" {
                                    img
                                        src="/images/hs-red-robe-family-2012.jpg"
                                        alt="Michael Drake in his red 2012 Westmoreland High School graduation robe holding his diploma beside Dad Russell Ballentine holding Summer and Mom"
                                        decoding="async";
                                    figcaption {
                                        "May 19, 2012 in the front yard: holding my Westmoreland High School diploma with Dad, Summer, and Mom."
                                    }
                                }
                                figure class="photo-card hs-grad-card" {
                                    img
                                        src="/images/hs-red-robe-papa-granny-2012.jpg"
                                        alt="Papa in his denim overalls, Michael Drake in his red 2012 high school graduation robe holding his diploma, and Granny on the green hill"
                                        decoding="async";
                                    figcaption {
                                        "May 19, 2012 on the hill behind the house: Papa in his overalls, me in my red robe, and Granny."
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // =========================================================================
            // ACT I: WESTERN KENTUCKY UNIVERSITY · CLIMBING THE HILL (2012 TO 2018)
            // =========================================================================
            section
                class="act-wku-hill"
                id="wku"
                aria-labelledby="wku-heading"
            {
                // Full-bleed WKU autumn hill, cherry blossoms, Guthrie Bell Tower & white squirrels stage
                div class="act-cinema-stage is-wku" {
                    img
                        src="/images/wku-hill-campus.jpg"
                        alt="Western Kentucky University Hill in golden autumn light with Cherry Hall, Guthrie Bell Tower, blooming pink cherry blossoms, crimson autumn trees, and two white squirrels"
                        class="cinema-stage-bg"
                        decoding="async";
                    div class="cinema-stage-scrim is-wku" aria-hidden="true" {}
                    div class="wku-petals-layer" aria-hidden="true" {
                        span class="wku-petal p1" {}
                        span class="wku-petal p2" {}
                        span class="wku-petal p3" {}
                        span class="wku-leaf l1" {}
                        span class="wku-petal p4" {}
                        span class="wku-leaf l2" {}
                        span class="wku-petal p5" {}
                        span class="wku-leaf l3" {}
                    }
                    div class="cinema-stage-inner" {
                        div class="cinema-stage-copy" {
                            p class="cinema-eyebrow is-wku" {
                                span class="eyebrow-dot is-crimson" aria-hidden="true" {}
                                "ACT I · WESTERN KENTUCKY UNIVERSITY · CLIMBING THE HILL (2012 TO 2018)"
                            }
                            h2 id="wku-heading" class="cinema-title" {
                                "Climbing the Hill beneath the Bell Tower."
                            }
                            p class="cinema-lead" {
                                "Leaving Red Tuttle Rd to climb the Hill in Bowling Green turned farm-town grit into scientific rigor. Walking past white squirrels on the limestone steps, blooming cherry blossoms, and golden autumn trees under the chimes of the Guthrie Bell Tower with Big Red spirit, I earned my Honors B.S. in Chemistry and Biology (2016) and my M.S. in Chemistry (2018) under Dr. Lawrence J. Hill, carrying Dad Russell Ballentine's surname on every degree and published paper."
                            }
                            div class="cinema-pills" {
                                span class="cinema-pill is-crimson" { "B.S. Chemistry & Biology · Honors (2016)" }
                                span class="cinema-pill" { "M.S. Chemistry · Nanomaterials (2018)" }
                                span class="cinema-pill" { "Michael Drake Ballentine" }
                            }
                            div class="cinema-actions" {
                                a href="/wku" class="btn btn-primary is-crimson" { "Explore the WKU Chapter ->" }
                                a href="#work" class="btn btn-secondary" { "Continue to Act II: Industry" }
                            }
                        }
                    }
                }

                // Authentic WKU keepsakes + verified nanomaterials research below the campus hero
                div class="wku-campus-body" {
                    div class="page-boundary" {
                        div class="wku-photo-triptych" {
                            figure class="wku-keepsake-card is-lead" {
                                img
                                    src="/images/wku-grad-dad-mom-2016.jpg"
                                    alt="Dad Russell Ballentine, Michael Drake in his WKU cap, gown, and Honors stole holding the red WKU Class of 2016 banner, and Mom outside E.A. Diddle Arena"
                                    decoding="async";
                                figcaption {
                                    "May 14, 2016 outside E.A. Diddle Arena: Dad, me holding the red WKU Class of 2016 banner, and Mom."
                                }
                            }
                            figure class="wku-keepsake-card is-portrait" {
                                img
                                    src="/images/drake-and-mom-graduation.jpg"
                                    alt="Michael Drake Stapleton and his mother celebrating his Western Kentucky University Honors graduation in May 2016"
                                    decoding="async";
                                figcaption {
                                    "May 2016: holding my Western Kentucky University Honors College diploma beside Mom."
                                }
                            }
                            figure class="wku-keepsake-card" {
                                img
                                    src="/images/wku-grad-granny-brother-2016.jpg"
                                    alt="Michael Drake in his WKU graduation gown and Honors medal beside his brother and Granny holding the crimson WKU Class of 2016 banner"
                                    decoding="async";
                                figcaption {
                                    "May 14, 2016 on the Hill: my brother, me in WKU regalia, and Granny holding the crimson Class of 2016 banner."
                                }
                            }
                        }

                        div class="nanomaterials-dossier wku-dossier" {
                            p class="chapter-tag" { "WKU Master's Research · Inorganic Chemistry & Nanomaterials (2016 to 2018)" }
                            h3 {
                                "Precision at the nanoscale: semiconductor quantum dots, ionic liquids, and catalytic heterostructures."
                            }
                            p class="nanomaterials-intro" {
                                "Between 2016 and 2018, I conducted graduate inorganic chemistry research under Dr. Lawrence J. Hill at Western Kentucky University, authoring my master's thesis and publishing under my legal name at the time, Michael Drake Ballentine. Standing beside the data at the ACS National Meeting gave me clarity: the physics of surfaces remains universal across every scale."
                            }
                            div class="wku-photo-triptych" aria-label="WKU nanomaterials lab and electron microscopy photos" {
                                figure class="wku-keepsake-card is-lead" {
                                    img
                                        src="/images/wku-tem-nanorods-2018.jpg"
                                        alt="Original transmission electron micrograph (20 nm scale bar) of high-aspect-ratio CdSe@CdS semiconductor nanorods decorated with dark platinum nanoparticles from April 2018"
                                        decoding="async";
                                    figcaption {
                                        "April 2018 TEM micrograph (20 nm scale bar): colloidal CdSe@CdS semiconductor nanorods decorated with platinum nanoparticles."
                                    }
                                }
                                figure class="wku-keepsake-card is-portrait" {
                                    img
                                        src="/images/wku-qd-red-uv-2018.jpg"
                                        alt="Clamped Pyrex beaker filled with colloidal quantum dots glowing vibrant neon red under a Newport UV arc lamp on a white laboratory stir plate in June 2018"
                                        decoding="async";
                                    figcaption {
                                        "June 2018 in the WKU lab: colloidal quantum dots glowing neon red under a Newport UV arc lamp."
                                    }
                                }
                                figure class="wku-keepsake-card is-portrait" {
                                    img
                                        src="/images/wku-schlenk-hood-2018.jpg"
                                        alt="Western Kentucky University chemistry fume hood with a Chemglass Schlenk line, reflux condenser, septum-capped flask in a heating mantle, and temperature controller in June 2018"
                                        decoding="async";
                                    figcaption {
                                        "June 2018 at WKU: air-free Chemglass Schlenk line, reflux condenser, and heating mantle inside the synthesis fume hood."
                                    }
                                }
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
                                    h4 { "04 / Quiet Rooms & Deep Focus" }
                                    p {
                                        "Diagnosed with autism and ADHD in graduate school and supported with quiet rooms and time to think deeply, I defended my thesis and carried experimental proof discipline straight into industry."
                                    }
                                }
                            }
                            div class="nanomaterials-bridge" {
                                "Climbing the Hill taught me that physical reality does not negotiate with guesswork. It rewards exact measurement."
                            }
                            div class="nanomaterials-links" {
                                a href="/wku" class="wku-primary-cta" {
                                    "Explore the WKU Chapter ->"
                                }
                                a href="https://digitalcommons.wku.edu/theses/2101/" target="_blank" rel="noopener noreferrer" {
                                    "Read 2018 Master's Thesis (TopSCHOLAR) ->"
                                }
                                a href="https://pubmed.ncbi.nlm.nih.gov/30931213/" target="_blank" rel="noopener noreferrer" {
                                    "Read 2019 Beilstein Paper (PMID 30931213) ->"
                                }
                                a href="/scholar" { "Open Scholar Index ->" }
                            }
                        }
                    }
                }
            }

            // =========================================================================
            // ACT II: INDUSTRY · FULL INDUSTRIAL ENGINEERING CAREER (2016 TO PRESENT)
            // =========================================================================
            section
                class="act-afternoon-bench work-chapter"
                id="work"
                aria-labelledby="work-heading"
            {
                // Full-bleed golden-afternoon industrial laboratory & manufacturing line stage
                div class="act-cinema-stage is-industry" {
                    img
                        src="/images/industry-bench.jpg"
                        alt="Late afternoon sunlight pouring through tall factory windows onto amber laboratory flasks, specialty industrial adhesive tape rolls, stainless calipers, engineering notebook, and manufacturing line"
                        class="cinema-stage-bg"
                        decoding="async";
                    div class="cinema-stage-scrim is-industry" aria-hidden="true" {}
                    div class="cinema-stage-inner" {
                        div class="cinema-stage-copy" {
                            p class="cinema-eyebrow is-industry" {
                                span class="eyebrow-dot is-warm" aria-hidden="true" {}
                                "ACT II · INDUSTRY · FORMULATION CHEMISTRY TO PLANT-FLOOR ENGINEERING"
                            }
                            h2 id="work-heading" class="cinema-title" {
                                "I improve both the product and the process that makes it."
                            }
                            p class="cinema-lead" {
                                "My industrial career spans four demanding shops: coatings sample discipline at Valspar, international silicone R&D with Soudal in Turnhout, Belgium, commercializing 303 Graphene and commanding HAZMAT response at Gold Eagle in Chicago, and serving as a 3M Engineer since 2024 in Springfield, Missouri. Every rung carried operator trust straight into measurable, multi-million-dollar results."
                            }
                            div class="cinema-pills" aria-label="Verified industrial milestones" {
                                span class="cinema-pill is-amber" { "$2.2M+ Documented Industrial Savings" }
                                span class="cinema-pill" { "Turnhout, Belgium International R&D" }
                                span class="cinema-pill" { "HAZMAT Incident Commander" }
                                span class="cinema-pill" { "303 Graphene TV Commercial & 6 Science Videos" }
                            }
                            div class="cinema-actions" {
                                a href="/path" class="btn btn-primary is-warm" { "Walk the Full Career Ladder ->" }
                                a href="#midnight-stage" class="btn btn-secondary" { "Continue to Act III: Sovereign Intelligence" }
                            }
                        }
                    }
                }

                // Complete 4-Rung Industrial Career Showcase
                div class="industry-body" {
                    div class="page-boundary" {
                        div class="industry-impact-strip" aria-label="Verified industrial impact totals" {
                            div class="industry-stat" {
                                span class="industry-stat-k" { "GOLD EAGLE CO. · FORMULATION & SOURCING" }
                                strong { "$1.2M" }
                                p { "Documented COVID-era alternate raw-material sourcing savings while commercializing 303 Graphene & Ceramic (SiO2) lines and serving as HAZMAT Incident Commander." }
                            }
                            div class="industry-stat" {
                                span class="industry-stat-k" { "3M ENGINEER SINCE 2024 · PPU SAVINGS" }
                                strong { "$1.0M" }
                                p { "Documented PPU cost savings earned through manufacturing change control, workflow mapping, line balancing, standard work, and direct operator partnership." }
                            }
                        }

                        div class="industry-rung-grid" aria-label="Four-stage industrial engineering career" {
                            article class="industry-rung-card" {
                                div class="industry-rung-head" {
                                    span class="industry-rung-num" { "01 · 2016" }
                                    span class="industry-rung-loc" { "VALSPAR · LAB INTERNSHIP" }
                                }
                                h3 { "Valspar Coatings Laboratory Internship" }
                                p {
                                    "Connected farm work ethic directly to industrial coatings chemistry, color matching, and bench sample discipline. "
                                    (render_his_words("I was the eager little lab rat, making samples and trying to get every detail right.", false))
                                }
                                p class="industry-rung-takeaway" {
                                    strong { "Built: " }
                                    "Repeatable bench formulation rigor and zero shortcuts on color and test panels."
                                }
                            }

                            article class="industry-rung-card" {
                                div class="industry-rung-head" {
                                    span class="industry-rung-num" { "02 · JUL 2018 TO MAY 2020" }
                                    span class="industry-rung-loc" { "SOUDAL · TURNHOUT, BELGIUM HQ" }
                                }
                                h3 { "R&D Chemist, Soudal (International Silicone R&D)" }
                                p {
                                    "Formulated and scaled industrial silicone products, supported quality systems and UL certification, and collaborated directly with Soudal's headquarters in Turnhout, Belgium. Learned beside the line that plant operators catch process drift long before lab metrics show it."
                                }
                                p class="industry-rung-takeaway" {
                                    strong { "Built: " }
                                    "A formula only works when production operators can run it reliably at plant scale."
                                }
                            }

                            article class="industry-rung-card is-featured" {
                                div class="industry-rung-head" {
                                    span class="industry-rung-num" { "03 · MAY 2020 TO MAR 2024" }
                                    span class="industry-rung-loc" { "GOLD EAGLE CO. · CHICAGO" }
                                }
                                h3 { "R&D Chemist, 303 Graphene & HAZMAT Incident Commander" }
                                p {
                                    "Developed and commercialized the 303 Graphene and Ceramic (SiO2) product lines, qualified alternate raw materials during COVID supply-chain disruption for roughly $1.2 million in documented sourcing savings, served as HAZMAT Incident Commander, and became one of the chemists trusted to explain product chemistry publicly on camera across a 2022 national TV commercial and 6 YouTube science videos."
                                }
                                div class="industry-card-links" {
                                    a href="https://www.youtube.com/watch?v=lReSVK2uXGc" target="_blank" rel="noopener noreferrer" {
                                        "Watch 2022 303 Graphene TV Commercial ->"
                                    }
                                    a href="https://www.goldeagle.com/303-graphene/" target="_blank" rel="noopener noreferrer" {
                                        "See 303 Graphene Product Line ->"
                                    }
                                    a href="/path#graphene-media-title" {
                                        "Watch all 6 videos on /path ->"
                                    }
                                }
                            }

                            article class="industry-rung-card is-current" {
                                div class="industry-rung-head" {
                                    span class="industry-rung-num" { "04 · SINCE 2024" }
                                    span class="industry-rung-loc" { "3M · SPRINGFIELD, MISSOURI" }
                                }
                                h3 { "3M Engineer since 2024 (Current Role)" }
                                p {
                                    "Led PPU manufacturing improvements through change control, workflow mapping, line balancing, standard work, and direct operator partnership to deliver $1,000,000 in documented PPU cost savings. Now uniting both sides of my industrial background in one seat: improving product chemistry and specifications alongside manufacturing reliability and operator ergonomics."
                                }
                                p class="industry-rung-takeaway" {
                                    strong { "Built: " }
                                    "Combined formulation chemistry and high-volume process control inside one engineering desk."
                                }
                            }
                        }

                        div class="industry-mentor-bridge" {
                            blockquote {
                                "\"Remember, Michael: at the end of the day, when you clock out and go home, it's just tacos.\""
                                cite { "Gina, my Taco Bell shift-leader mentor, still keeping industrial pressure in perspective" }
                            }
                            a class="text-link" href="/path" { "Read the full 8-stage career ladder, Six Sigma 4th attempt & all 6 chemistry videos on /path ->" }
                        }
                    }
                }
            }

            // =========================================================================
            // ACT III: SOVEREIGN INTELLIGENCE · MIDNIGHT IN THE BASEMENT
            // =========================================================================
            section
                class="midnight-basement-hero"
                id="midnight-stage"
                aria-labelledby="midnight-hero-heading"
            {
                div class="page-boundary midnight-hero-grid" {
                    div class="midnight-hero-copy" {
                        p class="cinema-eyebrow is-midnight" {
                            span class="eyebrow-dot is-warm" aria-hidden="true" {}
                            "ACT III · SOVEREIGN INTELLIGENCE · MIDNIGHT IN THE BASEMENT"
                        }
                        h2 id="midnight-hero-heading" class="cinema-title" {
                            "Two in the morning, real silicon in the basement, and proof you can run yourself."
                        }
                        p class="cinema-lead" {
                            "After the plant shift ends, the same physical measurement discipline moves down to my basement workbench: booting an NVIDIA DGX Spark bare-metal over Ethernet beside my Raspberry Pi 5 and basement iMac, cold-booting a pure-Omega compiler from 408 bytes, driving Blackwell tensor cores with zero NVIDIA kernel driver, and checking "
                            span data-lib-stat="theorems-plus" { "81,904+ Lean 4 theorems" }
                            " with zero skipped steps."
                        }
                        div class="cinema-pills" {
                            span class="cinema-pill is-amber" { "408-Byte Cold-Boot Compiler Seed" }
                            span class="cinema-pill" { "998.52 TFLOP/s GB10 VFIO · XID=0" }
                            span class="cinema-pill" data-lib-stat="dois-through" { "577 DOIs (through Paper #583)" }
                            span class="cinema-pill" data-lib-stat="theorems-pill" { "81,904+ Lean 4 Theorems · 0 sorry" }
                        }
                        div class="cinema-actions" {
                            a href="https://www.youtube.com/@interplane" target="_blank" rel="noopener noreferrer" class="btn btn-primary is-warm" { "Watch the Basement Lab on YouTube (@interplane) ->" }
                            a href="#flywheel" class="btn btn-secondary" { "Open Interactive System Map" }
                            a href="#prove-it" class="btn btn-secondary" { "Verify in 60 Seconds" }
                        }
                    }

                    div class="basement-video-grid" aria-label="Real basement lab frames from @interplane on YouTube" {
                        a
                            href="https://www.youtube.com/shorts/8ANTkBwUVjs"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="basement-video-card"
                        {
                            figure {
                                div class="basement-video-thumb" {
                                    img
                                        src="/images/basement-allen-imac.jpg"
                                        alt="Real iMac and keyboard on Michael Drake Stapleton's basement desk running the glowing ALLEN galaxy interface from @interplane on YouTube"
                                        decoding="async";
                                    span class="basement-video-pill" { "WATCH ON @INTERPLANE ->" }
                                }
                                figcaption {
                                    "From @interplane: ALLEN's persistent galaxy interface running live on my basement iMac."
                                }
                            }
                        }
                        a
                            href="https://www.youtube.com/shorts/g6v5ZdcYyNM"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="basement-video-card"
                        {
                            figure {
                                div class="basement-video-thumb" {
                                    img
                                        src="/images/basement-dgx-spark.jpg"
                                        alt="Real NVIDIA DGX Spark bare-metal boot on Michael Drake Stapleton's basement monitor showing smbios NVIDIA DGX Spark from @interplane on YouTube"
                                        decoding="async";
                                    span class="basement-video-pill" { "WATCH ON @INTERPLANE ->" }
                                }
                                figcaption {
                                    "From @interplane: bare-metal DGX Spark boot in the basement lab."
                                }
                            }
                        }
                    }
                }
            }

            section
                class="act-twilight-map flywheel-section"
                id="flywheel"
                aria-labelledby="flywheel-heading"
            {
                div class="flywheel-shell" {
                    div class="section-header" {
                        p class="eyebrow" {
                            span class="eyebrow-dot" aria-hidden="true" {}
                            "ACT III · SOVEREIGN INTELLIGENCE · INTERACTIVE ARCHITECTURE MAP"
                        }
                        h2 id="flywheel-heading" { "How software proofs, bounties, hardware control, and small boot seeds reinforce each other." }
                        p class="section-desc" {
                            "Click or tap any rung or the center chip in the interactive bench below to zoom in and see how verified test capsules (Rung 01), peer-checked task routing (Rung 02), fast bare-metal GPU control (Rung 03), and a tiny compiler seed (Rung 04) connect on real silicon. Click again to zoom back out. Unfinished work stays labeled OPEN / NOT BUILT YET beside what works today."
                        }
                    }

                    // Interactive Zoomable 4-Rung Silicon Instrument Stage (toolbar-free, 1-click zoom in & out)
                    div class="fwz-stage" id="flywheel-stage" {
                        div
                            class="fwz-viewport"
                            id="fwz-viewport"
                            tabindex="0"
                            role="region"
                            aria-label="Interactive Blackwell SM121 and DGX Spark GB10 4-Rung Silicon Instrument Stage. Click or tap any rung or the center chip to zoom in, and click or tap again to zoom back out."
                        {
                            canvas
                                id="fwz-canvas"
                                class="fwz-canvas"
                                width="1120"
                                height="540"
                                aria-label="Interactive Blackwell SM121 and DGX Spark GB10 4-Rung Closed-Loop Flywheel Instrument Bench"
                            {
                                "Interactive Silicon Instrument Stage requires JavaScript. See the static vector schematic and 4-rung breakdown below."
                            }
                            div class="fwz-overlay-top" aria-hidden="true" {
                                span class="fwz-lod-badge" id="fwz-lod-badge" { "BENCH OVERVIEW" }
                                span class="fwz-coords-readout tabular-nums" id="fwz-zoom-readout" { "1.00x · TAP TO ZOOM" }
                            }
                            div class="fwz-overlay-hint" aria-hidden="true" {
                                "TAP OR CLICK ANY RUNG OR CHIP TO ZOOM IN · CLICK AGAIN TO ZOOM OUT"
                            }
                        }

                        div class="fwz-hud" id="fwz-hud" {
                            div class="fwz-hud-main" {
                                div class="fwz-hud-meta" {
                                    span class="fwz-hud-tag" id="fwz-hud-tag" { "SYSTEM OVERVIEW · DGX SPARK GB10" }
                                    span class="fwz-hud-status is-verified" id="fwz-hud-status" { "4-STAGE LOOP" }
                                }
                                h3 class="fwz-hud-title" id="fwz-hud-title" {
                                    "4-Stage Hardware & Software Feedback Loop"
                                }
                                p class="fwz-hud-desc" id="fwz-hud-desc" {
                                    "Click any rung or the center chip to zoom in and inspect how verified test capsules, signed task routing, direct GPU tensor math, and an under-4 KiB compiler seed connect on real silicon."
                                }
                            }
                            div class="fwz-hud-metrics" {
                                div class="fwz-hud-metric" {
                                    span class="fwz-hud-metric-label" id="fwz-hud-m1-label" { "CORPUS & PROOFS" }
                                    strong class="fwz-hud-metric-val tabular-nums" id="fwz-hud-m1-val" { "633 .omp · 23 thm" }
                                }
                                div class="fwz-hud-metric" {
                                    span class="fwz-hud-metric-label" id="fwz-hud-m2-label" { "SILICON THROUGHPUT" }
                                    strong class="fwz-hud-metric-val tabular-nums" id="fwz-hud-m2-val" { "991.23 TFLOP/s" }
                                }
                                div class="fwz-hud-metric" {
                                    span class="fwz-hud-metric-label" id="fwz-hud-m3-label" { "REFLEX & FAULT FLOOR" }
                                    strong class="fwz-hud-metric-val tabular-nums" id="fwz-hud-m3-val" { "5.8 us · XID=0" }
                                }
                            }
                        }
                        p class="visually-hidden" id="fwz-status-live" role="status" aria-live="polite" {}
                    }

                    details class="fwz-schematic-details" {
                        summary class="fwz-schematic-summary" {
                            "Static Vector Schematic (Print / No-Script Reference)"
                        }
                        div class="flywheel-svg-box" {
                            (render_flywheel_svg())
                        }
                    }

                    div class="flywheel-grid" {
                        article class="flywheel-card rung-1" data-flywheel-card="1" {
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

                        article class="flywheel-card rung-2" data-flywheel-card="2" {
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

                        article class="flywheel-card rung-3" data-flywheel-card="3" {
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

                        article class="flywheel-card rung-4" data-flywheel-card="4" {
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

            // =========================================================================
            // ACT III (PART 2): MIDNIGHT IN THE BASEMENT (Full Circle Under the Stars)
            // =========================================================================
            div class="act-midnight-lab" id="midnight-basement" {
                // Live Silicon Instrument Telemetry Bar
                (render_telemetry_bar())

                // 4-Tile Verified Proof Summary Strip
                div class="page-boundary midnight-proof-strip" {
                    div class="sip-telemetry-grid" aria-label="Verified engineering proof summary" {
                        article class="sip-metric-card" {
                            p class="sip-metric-kicker" { "VERIFIED RESEARCH & PROOFS" }
                            p class="sip-metric-value tabular-nums" {
                                span data-lib-stat="dois-number" { "577" }
                                span class="sip-metric-unit" { "DOIs" }
                            }
                            p class="sip-metric-sub" {
                                span data-lib-stat="dois-through" { "577 DOIs (through Paper #583)" }
                                " · Owl Library + LABS N=324"
                            }
                            p class="sip-metric-note" {
                                span data-lib-stat="theorems-plus" { "81,904+ Lean 4 theorems" }
                                ", "
                                span data-lib-stat="controls-plus" { "5,497+ broken-model checks" }
                                ", 94/94 binary mutants killed, and live Zenodo 10.5281/zenodo.25069959."
                            }
                        }

                        article class="sip-metric-card" {
                            p class="sip-metric-kicker" { "GPU COMPUTE SPEED (ZERO NVIDIA.KO)" }
                            p class="sip-metric-value tabular-nums" {
                                "998.52"
                                span class="sip-metric-unit" { "TFLOP/s" }
                            }
                            p class="sip-metric-sub" { "48-SM GB10 VFIO + B200 27/27 zero-spill" }
                            p class="sip-metric-note" {
                                "Zero-CUDA SM121 tensor path on DGX Spark (nvidia.ko=0, XID=0) plus live B200 kernels beating CUB and tying cuBLAS."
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
                            p class="sip-metric-kicker" { "PROOF & TAMPER GATE (FLOOR)" }
                            p class="sip-metric-value tabular-nums" {
                                "0 sorry"
                                span class="sip-metric-unit" { "XID=0" }
                            }
                            p class="sip-metric-sub" { "Fail-closed verification gate" }
                            p class="sip-metric-note" {
                                "No skipped proof steps (0 native_decide), "
                                span class="nowrap-token" { "-DwarningAsError=true" }
                                ", 1-bit tamper -> "
                                span class="nowrap-token" { "rc=61" }
                                ", replay -> 409."
                            }
                        }
                    }
                }

                // 60-Second Proof, Live 72h Soak Counter & 3 Visual Teardown Charts
                (render_prove_it_and_teardown())

                // My Other Websites Strip (aienos.com, interplane.io, hopbot.org)
                section class="other-websites-section" aria-labelledby="other-websites-heading" {
                    div class="page-boundary" {
                        div class="other-websites-header" {
                            p class="eyebrow" {
                                span class="eyebrow-dot" aria-hidden="true" {}
                                "MY OTHER WEBSITES · LIVE OPEN SYSTEMS"
                            }
                            h2 id="other-websites-heading" { "Explore the rest of the live stack." }
                        }
                        div class="other-websites-grid" {
                            a href="https://www.aienos.com/" target="_blank" rel="noopener noreferrer" class="other-site-card" {
                                span class="other-site-tag" { "AIENOS.COM" }
                                strong { "AienOS & Pure Omega" }
                                p { "The pure-Omega operating stack, bare-silicon proofs, research papers, and Sovereign Intelligence releases." }
                                span class="other-site-cta" { "Visit aienos.com ->" }
                            }
                            a href="https://interplane.io/" target="_blank" rel="noopener noreferrer" class="other-site-card" {
                                span class="other-site-tag" { "INTERPLANE.IO" }
                                strong { "Interplane Forge & Online Compiler" }
                                p { "Self-hosted Git forge for all first-party repositories plus the live zero-install browser Omega compiler." }
                                span class="other-site-cta" { "Visit interplane.io ->" }
                            }
                            a href="https://hopbot.org/" target="_blank" rel="noopener noreferrer" class="other-site-card" {
                                span class="other-site-tag" { "HOPBOT.ORG" }
                                strong { "HopBot Autonomous Droids" }
                                p { "Local-first, proof-checked autonomous Omega droids and signed wire protocols built to run on hardware you own." }
                                span class="other-site-cta" { "Visit hopbot.org ->" }
                            }
                        }
                    }
                }

                // Verify It Yourself vs Explicit Honest Boundaries (OPEN / NOT_RUN)
                section class="verify-limits-section" id="verify" aria-labelledby="verify-heading" {
                    div class="verify-limits-grid" {
                        article class="verify-panel" {
                            span class="panel-badge is-verify" { "HOW TO CHECK THE PROOF YOURSELF" }
                            h2 id="verify-heading" { "Run the compiler and site checks on your own machine." }
                            p {
                                "Instead of trusting claims on a webpage, every result links to public code, SHA-256 checksums, and commands you can run locally on Apple Silicon macOS, Linux, or WSL 2 to confirm the build and tests pass."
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
                                    strong { "GB10 TinyLlama-1.1B benchmark receipt (VERIFIED 2026-12-11): " }
                                    "Earlier withdrawn receipt "
                                    code { "gb10_canonical_1789907893_4d762" }
                                    " is superseded by "
                                    code { "gb10_canonical_vfio_20261211" }
                                    " ("
                                    code { "benchmarks-mv" }
                                    " commit "
                                    code { "c8dd81ad" }
                                    ", 100% pure seeded OM-2 over Zero-"
                                    code { "nvidia.ko" }
                                    " VFIO, verbatim TinyLlama-1.1B-Chat-v1.0 BF16 weights SHA-256 "
                                    code { "6e6001da..." }
                                    ", "
                                    code { "FULL_WORKLOAD_GPU_PASS" }
                                    ", "
                                    code { "XID_DELTA=0" }
                                    ", CPU FP32 parity "
                                    code { "top1=3681" }
                                    " + "
                                    code { "lm_head" }
                                    " corruption negative control PASS): "
                                    strong { "750.94 tok/s" }
                                    " at C=64 (1.36x over historical 553.14 tok/s), "
                                    strong { "3.696 us" }
                                    " p50 fork, "
                                    strong { "500.0x" }
                                    " KV memory reduction (704 MiB vs 352,000 MiB), and live 32K paged-KV GPU decode (65.43 tok/s across 16 branches)."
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
                                    strong { "Physical Ethernet verified & open physical / math gaps: " }
                                    "Pure seeded OM-2 "
                                    code { "telepathy.om" }
                                    " ("
                                    code { "omega-telepathy" }
                                    " commit "
                                    code { "55dcfdb" }
                                    ") verified "
                                    strong { "60,000 live wire ops" }
                                    " (120,000 frames, 0 drops, 40,000/40,000 negative controls rejected, up to 5,510 combined ops/sec) across physical Spark 10GbE <-> Pi 5 1GbE Ethernet (raw L2 0x88B5 + unprivileged UDP :8850); 2-host hardware ConnectX-7 RDMA / RoCEv2 NIC-bypass remains "
                                    strong { "BLOCKED_HARDWARE / NOT_RUN" }
                                    " (zero QSFP112 cables or second RDMA peer physically attached); 4D SU(3) Yang-Mills Wave 10 ("
                                    code { "yang" }
                                    " commit "
                                    code { "b297625c" }
                                    ") tightened the open fixed-spacing analytic canyon to "
                                    code { "[1.1320, 13]" }
                                    " (UV 1-clique 15 -> 13, IR 4-link plaquette 1.1215 -> 1.1320, dual Lean 4 proofs 0 sorry / 0 native_decide + bit-exact MacBook == Spark pure-OM-2 interval certifiers), while physical "
                                    code { "beta = 6.0" }
                                    ", the remaining crossover canyon "
                                    code { "(1.1320, 13)" }
                                    ", and continuous-spacetime Clay Millennium closure ("
                                    code { "a -> 0" }
                                    ") remain "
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

                // Four Core Organs (Atlas, AEGIS, AIEN, Symphony)
                section class="pillars-section" aria-labelledby="pillars-heading" {
                    div class="container" {
                        div class="section-header" {
                            p class="eyebrow" {
                                span class="eyebrow-dot" aria-hidden="true" {}
                                "FOUR CORE ORGANS"
                            }
                            h2 id="pillars-heading" { "Four systems, each with one clear job." }
                            p class="section-desc" {
                                "Separating identity, security defense, local AI execution, and multi-model orchestration keeps any single layer from gaining unchecked authority."
                            }
                        }

                        div class="grid cards-grid" {
                            article class="pillar-card" {
                                div class="pillar-marker" { "01 · IDENTITY & LIMITS" }
                                h3 { a href="/atlas" { "Atlas" } }
                                p {
                                    "My personal memory store, values, and human approval boundaries kept separate from AI model weights."
                                }
                                a href="/atlas" class="card-link" { "Explore Atlas ->" }
                            }

                            article class="pillar-card" {
                                div class="pillar-marker" { "02 · SECURITY DEFENSE" }
                                h3 { a href="/aegis" { "AEGIS" } }
                                p {
                                    "On-premise network defense watching boundaries, detecting intrusions, containing threats, and preserving tamper-evident logs (59 of 62 checks passed)."
                                }
                                a href="/aegis" class="card-link" { "Inspect Defense Protocol ->" }
                            }

                            article class="pillar-card" {
                                div class="pillar-marker" { "03 · LOCAL AI ENGINE" }
                                h3 { a href="/aien" { "AIEN" } }
                                p {
                                    "Compiled local AI runtime keeping API keys in hardware TPM memory and executing models on dedicated Grace Blackwell silicon with zero cloud lock-in."
                                }
                                a href="/aien" class="card-link" { "Review Architecture ->" }
                            }

                            article class="pillar-card" {
                                div class="pillar-marker" { "04 · TEAM WORKFLOW" }
                                h3 { a href="/symphony" { "Atlas Symphony" } }
                                p {
                                    "Operator-led process for coordinating multiple AI models in separate lanes, with independent checks and final human sign-off."
                                }
                                a href="/symphony" class="card-link" { "View Orchestration Map ->" }
                            }
                        }
                    }
                }

                // Verified GB10 VFIO Receipt & Workstation Audit Banner
                section class="proof-section" aria-labelledby="proof-heading" {
                    div class="container" {
                        div class="proof-box" {
                            div class="proof-header" {
                                span class="badge is-verified" { "VERIFIED GB10 VFIO RECEIPT (2026-12-11) & WORKSTATION LEDGER (PARTIAL)" }
                                h2 id="proof-heading" { "Verified GB10 Inference & Workstation Telemetry" }
                                p class="section-desc" {
                                    "Superseded historical receipt gb10_canonical_1789907893_4d762 with gb10_canonical_vfio_20261211 (benchmarks-mv commit c8dd81ad, pure seeded OM-2 over Zero-nvidia.ko VFIO, TinyLlama-1.1B-Chat-v1.0 BF16 SHA-256 6e6001da..., FULL_WORKLOAD_GPU_PASS, XID_DELTA=0, CPU FP32 parity top1=3681 + lm_head negative control PASS) alongside my SHA-deduped workstation audit."
                                }
                            }
                            div class="proof-stats grid stats-grid" {
                                div class="stat-card" {
                                    p class="stat-value tabular-nums" { "750.94" }
                                    p class="stat-unit" { "tok/s · VERIFIED (C=64)" }
                                    p class="stat-label" { "TinyLlama-1.1B BF16 pure OM-2 VFIO continuous batching (1.36x over 553.14)" }
                                }
                                div class="stat-card" {
                                    p class="stat-value tabular-nums" { "3.696" }
                                    p class="stat-unit" { "microseconds p50 fork · VERIFIED" }
                                    p class="stat-label" { "32K shared-prefix paged-KV fork + live 65.43 tok/s 16-branch GPU decode" }
                                }
                                div class="stat-card" {
                                    p class="stat-value tabular-nums" { "500.0x" }
                                    p class="stat-unit" { "memory reduction · VERIFIED" }
                                    p class="stat-label" { "704 MiB physical paged BF16 KV pool vs 352,000 MiB naive replication" }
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

                // AIEN Avatar Showcase
                section class="latest-work" id="latest" aria-labelledby="latest-heading" {
                    div class="page-boundary latest-work-grid" {
                        div {
                            p class="portrait-index" { "LOCAL AI & DEFENSE" }
                            h2 id="latest-heading" { "Atlas, AEGIS, and AIEN in action." }
                        }
                        div {
                            p {
                                "Atlas brings together the discipline I learned in chemistry, the accountability I learned in manufacturing, the care I learned through family and community, and years of independent work in software and AI."
                            }
                            p {
                                "AEGIS extends Atlas into an on-prem defender for authorized networks, passing 59 of 62 checks (95.2%) in its frozen evaluation suite. AIEN expands this foundation into a compiled local AI runtime on dedicated Grace Blackwell silicon with hardware-protected keys and verified 2.06 microsecond sequence branching."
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
                                    "Meet AIEN: a brave butterfly mind built for user-owned AI, guarding boundaries and running directly on your own hardware."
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
            }
        }
    }
}
