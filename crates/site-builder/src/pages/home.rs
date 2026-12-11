use maud::{html, Markup};
use crate::components::telemetry::render_telemetry_bar;
use crate::components::voicemark::render_his_words;

fn render_red_tuttle_svg() -> Markup {
    html! {
        svg
            class="red-tuttle-scene"
            viewBox="0 0 640 440"
            role="img"
            aria-label="Starry Tennessee night sky over Red Tuttle with subtle constellations, a glowing Moon with soft lunar maria, distant rolling treeline and fence posts, a dark country farm road receding toward the horizon, and one lone wooden utility pole with Papa's warm sodium-amber streetlight shining over the pavement"
        {
            defs {
                linearGradient id="rt-sky" x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0%" stop-color="#050811" {}
                    stop offset="48%" stop-color="#091022" {}
                    stop offset="82%" stop-color="#141d31" {}
                    stop offset="100%" stop-color="#1e2538" {}
                }
                radialGradient id="rt-milky" cx="38%" cy="22%" r="60%" {
                    stop offset="0%" stop-color="#f7f1e3" stop-opacity="0.07" {}
                    stop offset="45%" stop-color="#93c5fd" stop-opacity="0.04" {}
                    stop offset="100%" stop-color="#050811" stop-opacity="0" {}
                }
                radialGradient id="rt-moon-halo" cx="50%" cy="50%" r="50%" {
                    stop offset="0%" stop-color="#fbf7ec" stop-opacity="0.42" {}
                    stop offset="38%" stop-color="#f7f1e3" stop-opacity="0.16" {}
                    stop offset="72%" stop-color="#f7f1e3" stop-opacity="0.04" {}
                    stop offset="100%" stop-color="#f7f1e3" stop-opacity="0" {}
                }
                radialGradient id="rt-moon-disc" cx="38%" cy="34%" r="68%" {
                    stop offset="0%" stop-color="#fffdf7" {}
                    stop offset="65%" stop-color="#f4ebd8" {}
                    stop offset="100%" stop-color="#d8ccb4" {}
                }
                radialGradient id="rt-lamp-glow" cx="50%" cy="50%" r="50%" {
                    stop offset="0%" stop-color="#fffbeb" stop-opacity="1" {}
                    stop offset="20%" stop-color="#fde68a" stop-opacity="0.82" {}
                    stop offset="52%" stop-color="#f59e0b" stop-opacity="0.34" {}
                    stop offset="82%" stop-color="#d97706" stop-opacity="0.10" {}
                    stop offset="100%" stop-color="#f59e0b" stop-opacity="0" {}
                }
                linearGradient id="rt-cone-outer" x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0%" stop-color="#fde68a" stop-opacity="0.34" {}
                    stop offset="35%" stop-color="#f59e0b" stop-opacity="0.18" {}
                    stop offset="76%" stop-color="#d97706" stop-opacity="0.06" {}
                    stop offset="100%" stop-color="#f59e0b" stop-opacity="0" {}
                }
                linearGradient id="rt-cone-core" x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0%" stop-color="#fffbeb" stop-opacity="0.54" {}
                    stop offset="30%" stop-color="#fbbf24" stop-opacity="0.28" {}
                    stop offset="75%" stop-color="#f59e0b" stop-opacity="0.08" {}
                    stop offset="100%" stop-color="#f59e0b" stop-opacity="0" {}
                }
                radialGradient id="rt-road-glow" cx="50%" cy="50%" r="50%" {
                    stop offset="0%" stop-color="#fde68a" stop-opacity="0.48" {}
                    stop offset="44%" stop-color="#f59e0b" stop-opacity="0.22" {}
                    stop offset="78%" stop-color="#b45309" stop-opacity="0.08" {}
                    stop offset="100%" stop-color="#f59e0b" stop-opacity="0" {}
                }
                linearGradient id="rt-road-grad" x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0%" stop-color="#141a28" {}
                    stop offset="100%" stop-color="#080c15" {}
                }
                linearGradient id="rt-pole-grad" x1="0" y1="0" x2="1" y2="0" {
                    stop offset="0%" stop-color="#7c4e29" {}
                    stop offset="36%" stop-color="#432a19" {}
                    stop offset="100%" stop-color="#1d130d" {}
                }
            }

            // Layered starry night sky + faint Milky Way wash
            rect width="640" height="440" rx="14" fill="url(#rt-sky)" {}
            ellipse cx="268" cy="112" rx="280" ry="120" fill="url(#rt-milky)" transform="rotate(-14 268 112)" {}

            // Subtle country constellations (delicate hairline links)
            g class="rt-constellations" stroke="#f7f1e3" stroke-width="0.7" stroke-opacity="0.16" fill="none" aria-hidden="true" {
                polyline points="204,54 246,44 284,62 322,52 346,78 312,92 284,62" {}
                polyline points="434,42 478,56 520,44 558,72" {}
            }

            // Layered multi-temperature starfield (lunar cream, warm amber, pale blue-white)
            g class="rt-stars" aria-hidden="true" {
                circle class="rt-star" cx="44" cy="40" r="1.2" fill="#f7f1e3" opacity="0.76" {}
                circle class="rt-star rt-star-twinkle" cx="84" cy="26" r="1.5" fill="#fffbeb" opacity="0.90" {}
                circle class="rt-star" cx="164" cy="36" r="1.0" fill="#dbeafe" opacity="0.66" {}
                circle class="rt-star rt-star-twinkle" cx="204" cy="54" r="1.7" fill="#fef3c7" opacity="0.92" {}
                circle class="rt-star" cx="246" cy="44" r="1.4" fill="#f7f1e3" opacity="0.82" {}
                circle class="rt-star rt-star-twinkle" cx="284" cy="62" r="1.6" fill="#fffbeb" opacity="0.88" {}
                circle class="rt-star" cx="322" cy="52" r="1.3" fill="#dbeafe" opacity="0.78" {}
                circle class="rt-star" cx="346" cy="78" r="1.4" fill="#fef3c7" opacity="0.82" {}
                circle class="rt-star" cx="312" cy="92" r="1.2" fill="#f7f1e3" opacity="0.72" {}
                circle class="rt-star" cx="386" cy="48" r="1.0" fill="#f7f1e3" opacity="0.62" {}
                circle class="rt-star rt-star-twinkle" cx="434" cy="42" r="1.5" fill="#fffbeb" opacity="0.86" {}
                circle class="rt-star" cx="478" cy="56" r="1.3" fill="#fde68a" opacity="0.80" {}
                circle class="rt-star rt-star-twinkle" cx="520" cy="44" r="1.8" fill="#fef3c7" opacity="0.92" {}
                circle class="rt-star" cx="558" cy="72" r="1.4" fill="#dbeafe" opacity="0.78" {}
                circle class="rt-star" cx="598" cy="48" r="1.2" fill="#f7f1e3" opacity="0.74" {}
                circle class="rt-star" cx="58" cy="148" r="1.0" fill="#f7f1e3" opacity="0.54" {}
                circle class="rt-star rt-star-twinkle" cx="186" cy="126" r="1.4" fill="#fffbeb" opacity="0.78" {}
                circle class="rt-star" cx="240" cy="158" r="0.9" fill="#f7f1e3" opacity="0.48" {}
                circle class="rt-star" cx="298" cy="134" r="1.0" fill="#dbeafe" opacity="0.56" {}
                circle class="rt-star" cx="534" cy="116" r="1.2" fill="#f7f1e3" opacity="0.66" {}
                circle class="rt-star rt-star-twinkle" cx="584" cy="146" r="1.5" fill="#fef3c7" opacity="0.82" {}
                circle class="rt-star" cx="40" cy="202" r="0.9" fill="#f7f1e3" opacity="0.44" {}
                circle class="rt-star" cx="268" cy="194" r="0.9" fill="#f7f1e3" opacity="0.42" {}
                circle class="rt-star" cx="568" cy="190" r="1.0" fill="#f7f1e3" opacity="0.50" {}
                circle class="rt-star" cx="614" cy="108" r="1.1" fill="#f7f1e3" opacity="0.60" {}
            }

            // Luminous Moon with soft lunar maria detail ("love you to the moon and back")
            g class="rt-moon" {
                circle cx="118" cy="92" r="76" fill="url(#rt-moon-halo)" {}
                circle cx="118" cy="92" r="30" fill="url(#rt-moon-disc)" {}
                // Subtle lunar maria / crater texture shadows
                ellipse cx="108" cy="84" rx="8" ry="6" fill="#c2b49a" opacity="0.34" transform="rotate(-18 108 84)" {}
                ellipse cx="126" cy="98" rx="9" ry="6.5" fill="#b8aa8e" opacity="0.28" transform="rotate(14 126 98)" {}
                circle cx="114" cy="104" r="4.5" fill="#c2b49a" opacity="0.24" {}
                circle cx="127" cy="80" r="3.8" fill="#c2b49a" opacity="0.22" {}
                // Gentle 4-point star glint near the Moon
                path
                    d="M 164 66 L 166 72 L 172 74 L 166 76 L 164 82 L 162 76 L 156 74 L 162 72 Z"
                    fill="#fef3c7"
                    opacity="0.88" {}
            }

            // Distant Tennessee hills and dark country pasture ridges
            path d="M 0 264 Q 108 228 232 248 Q 348 260 476 234 Q 564 220 640 246 L 640 440 L 0 440 Z" fill="#0b1120" {}
            path d="M 0 286 Q 94 258 216 270 Q 332 280 446 264 Q 554 250 640 272 L 640 440 L 0 440 Z" fill="#070c17" {}

            // Detailed Tennessee treeline silhouette (pines, cedars, oaks along ridge)
            g fill="#050912" aria-hidden="true" {
                path d="M 6 284 L 15 244 L 24 284 Z M 22 282 L 34 234 L 46 282 Z M 44 282 L 54 246 L 64 282 Z M 64 284 L 74 254 L 84 284 Z" {}
                ellipse cx="106" cy="268" rx="22" ry="14" {}
                ellipse cx="132" cy="272" rx="18" ry="11" {}
                path d="M 520 266 L 530 232 L 540 266 Z M 538 268 L 552 222 L 566 268 Z M 564 270 L 578 218 L 592 270 Z M 592 272 L 604 234 L 616 272 Z M 614 274 L 626 242 L 638 274 Z" {}
            }

            // Wooden pasture fence posts and wire receding along left shoulder
            g stroke="#223047" stroke-width="2.1" opacity="0.78" aria-hidden="true" {
                line x1="82" y1="382" x2="82" y2="344" {}
                line x1="138" y1="340" x2="138" y2="309" {}
                line x1="184" y1="308" x2="184" y2="285" {}
                line x1="222" y1="286" x2="222" y2="270" {}
                line x1="82" y1="356" x2="222" y2="275" stroke-width="1.1" {}
                line x1="82" y1="368" x2="222" y2="281" stroke-width="1.1" {}
            }

            // Dark country farmtown road (Red Tuttle) receding into the night horizon
            polygon points="282,262 316,262 580,440 104,440" fill="#131a28" {}
            polygon points="288,262 310,262 552,440 132,440" fill="url(#rt-road-grad)" {}

            // Worn center dashes receding down Red Tuttle
            line x1="299" y1="266" x2="344" y2="434" stroke="#3b4861" stroke-width="2" stroke-dasharray="10 12" opacity="0.65" {}

            // Warm sodium-amber pool of light spilled directly across the dark asphalt
            ellipse class="papa-road-pool" cx="358" cy="382" rx="166" ry="48" fill="url(#rt-road-glow)" {}

            // Multi-stop volumetric sodium-vapor light cones pouring from Papa's streetlight
            polygon class="papa-light-cone papa-light-cone-outer" points="348,128 184,418 532,418 386,128" fill="url(#rt-cone-outer)" {}
            polygon class="papa-light-cone papa-light-cone-core" points="356,128 242,404 474,404 378,128" fill="url(#rt-cone-core)" {}

            // Soft drifting golden fireflies & warm motes in the grass and beam
            g class="rt-fireflies" aria-hidden="true" {
                circle class="rt-star-twinkle" cx="156" cy="378" r="2.1" fill="#fde68a" opacity="0.82" {}
                circle class="rt-star-twinkle" cx="212" cy="346" r="1.7" fill="#fbbf24" opacity="0.72" {}
                circle class="rt-star-twinkle" cx="326" cy="252" r="1.6" fill="#fffbeb" opacity="0.68" {}
                circle class="rt-star-twinkle" cx="408" cy="296" r="1.8" fill="#fde68a" opacity="0.74" {}
                circle class="rt-star-twinkle" cx="526" cy="364" r="2.0" fill="#fbbf24" opacity="0.76" {}
            }

            // One lone weathered wooden utility pole standing on the right shoulder
            polygon points="462,102 475,102 486,432 456,432" fill="url(#rt-pole-grad)" {}
            // Subtle warm sodium rim-light along the left edge of the pole
            line x1="462" y1="104" x2="456" y2="430" stroke="#fbbf24" stroke-width="1.6" opacity="0.54" {}
            // Utility insulator cap and steel mounting clamp
            rect x="464" y="96" width="9" height="7" rx="2" fill="#475569" {}
            rect x="458" y="116" width="21" height="7" rx="2" fill="#334155" {}

            // Curved galvanized steel streetlight arm arching over Red Tuttle
            path d="M 464 120 C 436 96, 396 102, 368 120" fill="none" stroke="#64748b" stroke-width="4.8" stroke-linecap="round" {}
            path d="M 464 120 C 436 96, 396 102, 368 120" fill="none" stroke="#fbbf24" stroke-width="1.3" stroke-linecap="round" opacity="0.50" {}

            // Interactive Papa's Streetlight lamp head + tactile pull chain
            g
                id="papa-lamp-hit"
                class="papa-lamp-hit"
                role="button"
                tabindex="0"
                aria-label="Tap Papa's streetlight to switch the light and cycle reflections"
            {
                circle class="papa-lamp-halo" cx="366" cy="128" r="58" fill="url(#rt-lamp-glow)" {}
                path d="M 345 124 C 352 113, 378 113, 389 124 L 383 128 L 349 128 Z" fill="#1e293b" stroke="#64748b" stroke-width="1.1" {}
                ellipse cx="366" cy="128" rx="14" ry="5.8" fill="#fffbeb" {}
                line x1="392" y1="120" x2="392" y2="162" stroke="#fcd34d" stroke-width="1.5" stroke-dasharray="2 3" opacity="0.90" {}
                circle cx="392" cy="166" r="4.2" fill="#fbbf24" stroke="#fffbeb" stroke-width="1" {}
                circle cx="372" cy="138" r="60" fill="transparent" {}
            }

            // Quiet poetic inscription along bottom left of frame
            text
                x="24"
                y="418"
                fill="#d5cbb8"
                font-family="ui-monospace, SFMono-Regular, Menlo, monospace"
                font-size="11"
                font-weight="600"
                letter-spacing="1.6"
                opacity="0.86"
            {
                "RED TUTTLE · LOVE YOU TO THE MOON AND BACK"
            }
        }
    }
}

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
                        "ACT IV · MIDNIGHT IN THE LAB · VERIFY IT YOURSELF IN 60 SECONDS"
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
                // Full-bleed live starry night sky, Moon, Tennessee ridge & Papa's streetlight canvas
                canvas
                    id="red-tuttle-sky"
                    class="red-tuttle-sky-canvas"
                    aria-hidden="true"
                {}
                div class="celestial-scrim" aria-hidden="true" {}

                div class="celestial-inner hero-inner" {
                    div class="celestial-grid hero-human-grid" {
                        div class="celestial-copy hero-human-copy" {
                            p class="eyebrow hero-eyebrow-warm" {
                                span class="eyebrow-dot is-warm" aria-hidden="true" {}
                                "RED TUTTLE, TENNESSEE · UNDER PAPA'S STREETLIGHT"
                            }
                            h1 id="hero-heading" class="hero-title" {
                                "Michael Drake Stapleton"
                                span class="hero-title-accent is-warm" {
                                    "My Adventure from Red Tuttle to the Moon and Back."
                                }
                            }
                            p class="hero-lead" {
                                "I am a stubborn truth-seeker and a curious, slightly mischievous country kid from Red Tuttle, a dark farmtown road in Tennessee, wired with autism and ADHD to ask the forbidden \"why?\" nobody else wants to ask and poke the box until it breaks. Allergic to fake authority and hidden walls, I dig until my shovel hits bedrock truth: \"love you to the moon and back\" is our family saying, and this open notebook shares the people who raised me, the work I do, and the machines I build from scratch."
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
                                    "Papa paid out of his own pocket to put a streetlight on Red Tuttle so his grandsons would be safe walking in the dark. Real care does not make speeches about safety. It turns a light on so you can see the road yourself."
                                }
                            }

                            div class="hero-actions" {
                                a href="#golden-hour" class="btn btn-primary is-warm" { "Watch Dawn Break ->" }
                                a href="#flywheel" class="btn btn-secondary" { "Interactive System Map" }
                                a href="#prove-it" class="btn btn-secondary" { "Verify in 60 Seconds" }
                                a href="/interest" class="btn btn-secondary" { "Say Hello" }
                            }

                            div class="zero-ask-strip" role="note" aria-label="Zero-ask pledge" {
                                span {
                                    strong { "Nothing for sale: " }
                                    "No login, no email wall, no waitlist, no cookies, and no trackers."
                                }
                                span class="zero-ask-pill" { "CHECK DEVTOOLS -> NETWORK" }
                            }
                        }

                        div class="celestial-stage" {
                            figure class="red-tuttle-frame" {
                                (render_red_tuttle_svg())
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
            // SUNRISE TRANSITION + ACT I: GOLDEN HOUR ON THE PORCH (Warm Linen Paper)
            // =========================================================================
            section
                class="act-golden-hour home-chapter"
                id="golden-hour"
                aria-labelledby="life-heading"
            {
                div class="page-boundary" {
                    header class="section-lead" {
                        p class="portrait-index" { "ACT I · GOLDEN HOUR ON THE PORCH" }
                        div {
                            h2 id="life-heading" { "The people who lit the road before any silicon." }
                            p {
                                "I survived a childhood that taught me to hide, and became a man who lives in the open. I started average, wanted excellence, and learned to outwork the distance between the two. Everything I build begins right here on this porch, with the family who taught me what real courage and honest work look like."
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
                                        "Mom has been my warrior, my best friend, and my hero. She fought to bring my brother and me to safety, went back to high school in her forties, finished what life interrupted, and earned her GED. I watched her cross that stage, and she stood beside me when I crossed mine at Western Kentucky University in May 2016."
                                    }
                                    p {
                                        "Everything I build traces back to her endurance. When skeptics doubted whether a country kid outside traditional software engineering could build native cognitive engines or bare-silicon proof systems, I turned that doubt into fuel."
                                    }
                                }
                                div class="mom-story-gallery" {
                                    figure class="photo-card primary" {
                                        img
                                            src="/images/drake-and-mom-graduation.jpg"
                                            alt="Michael Drake Stapleton and his mother celebrating his Western Kentucky University graduation together in May 2016"
                                            loading="eager";
                                        figcaption {
                                            "May 2016: Celebrating my Western Kentucky University graduation with Mom beside me."
                                        }
                                    }
                                    figure class="photo-card secondary" {
                                        img
                                            src="/images/mom-graduation-ceremony.jpg"
                                            alt="Michael Drake Stapleton's mother wearing her graduation gown at her GED ceremony"
                                            decoding="async";
                                        figcaption {
                                            "Mom at her GED graduation, finishing what life interrupted."
                                        }
                                    }
                                }
                            }
                        }

                        article class="family-story" {
                            p class="chapter-tag" { "Red Tuttle · Love You to the Moon and Back" }
                            h3 { "The family who formed me." }
                            p {
                                "Granny and Papa gave me land, roots, and a humble home on the farm along Red Tuttle. Papa put a streetlight up on that dark country road out of his own pocket so his grandsons could walk safely at night, and \"love you to the moon and back\" became the words my family still lives by. My sister Victoria, my little brother, Granny, Devin, and Mom remain the anchor of my life. Software and engineering are not separate from that foundation: keep faith with the people, measure reality honestly, and leave something stronger behind."
                            }
                            figure class="photo-card family-group-photo" {
                                img
                                    src="/images/family-group-photo.jpg"
                                    alt="Family group photo showing Victoria, Granny holding Ruby the dachshund, Summer, Michael Drake Stapleton, Devin, and Drake's mother, with his brother kneeling in front"
                                    decoding="async";
                                figcaption {
                                    "Left to right: Victoria, Granny holding Ruby, Summer, me, Devin, and Mom, with my brother kneeling front and center. Dad and Papa are with me in spirit."
                                }
                            }
                        }

                        article class="family-story dad-story" {
                            p class="chapter-tag" { "Ballentine Day · December 3, 2007" }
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
                                a href="/dad" class="dad-memorial-link" {
                                    "Read the full memorial for Russell Ballentine ->"
                                }
                            }
                        }
                    }
                }
            }

            // =========================================================================
            // ACT II: AFTERNOON BENCH (Chemistry, Plant Floor & Current 3M Role)
            // =========================================================================
            section
                class="act-afternoon-bench home-chapter work-chapter"
                id="work"
                aria-labelledby="work-heading"
            {
                div class="page-boundary" {
                    header class="section-lead" {
                        p class="portrait-index" { "ACT II · AFTERNOON BENCH: CHEMISTRY & 3M FLOOR" }
                        div {
                            h2 id="work-heading" { "Every rung on the ladder built the next one." }
                            p {
                                "The farm taught me to respect the person closest to the work. Taco Bell taught me to serve a crew. Valspar and graduate research turned that discipline into chemistry. Soudal and Gold Eagle taught me to earn operator trust on real production lines. At 3M, where I work today as a Product Engineer, that whole ladder produced $1 million in cost savings through PPU improvements."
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
                            strong { "2024 to Present · 3M" }
                            span { "Manufacturing Engineer delivering $1 million in PPU cost savings, advancing to Product Engineer in February 2026" }
                        }
                        article {
                            strong { "2025 onward · Independent Systems Builder" }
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

                    a class="text-link" href="/path" { "Walk the full career ladder from Red Tuttle to 3M Product Engineering" }
                }
            }

            // =========================================================================
            // ACT III: TWILIGHT WORKSHOP (Interactive 4-Rung Architecture Map)
            // =========================================================================
            section
                class="act-twilight-map flywheel-section"
                id="flywheel"
                aria-labelledby="flywheel-heading"
            {
                div class="flywheel-shell" {
                    div class="section-header" {
                        p class="eyebrow" {
                            span class="eyebrow-dot" aria-hidden="true" {}
                            "ACT III · TWILIGHT WORKSHOP · INTERACTIVE ARCHITECTURE MAP"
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
            // ACT IV: MIDNIGHT IN THE LAB (Full Circle Under the Stars)
            // =========================================================================
            div class="act-midnight-lab" id="midnight-lab" {
                // Live Silicon Instrument Telemetry Bar
                (render_telemetry_bar())

                // 4-Tile Verified Proof Summary Strip
                div class="page-boundary midnight-proof-strip" {
                    div class="sip-telemetry-grid" aria-label="Verified engineering proof summary" {
                        article class="sip-metric-card" {
                            p class="sip-metric-kicker" { "VERIFIED RESEARCH & PROOFS" }
                            p class="sip-metric-value tabular-nums" {
                                "577"
                                span class="sip-metric-unit" { "DOIs" }
                            }
                            p class="sip-metric-sub" { "577/577 Owl Library + LABS N=324 record" }
                            p class="sip-metric-note" {
                                "81,904+ Lean 4 theorems, 5,497+ broken-model checks, 94/94 binary mutants killed, and live Zenodo 10.5281/zenodo.25069959."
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

                // Historical GB10 Receipt & Workstation Audit Banner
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
