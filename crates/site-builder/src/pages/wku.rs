use maud::{html, Markup};
use crate::components::voicemark::render_his_words;

pub fn render_bell_tower_svg() -> Markup {
    html! {
        svg
            class="wku-bell-tower-svg"
            viewBox="0 0 180 220"
            role="img"
            aria-label="Architectural line illustration of the Guthrie Bell Tower rising atop the Hill at Western Kentucky University"
        {
            defs {
                linearGradient id="wku-hill-grad" x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0%" stop-color="#b01e24" stop-opacity="0.22" {}
                    stop offset="100%" stop-color="#b01e24" stop-opacity="0.04" {}
                }
            }
            // Sun / chime halo behind spire
            circle cx="90" cy="48" r="34" fill="none" stroke="#c4953a" stroke-width="1" stroke-dasharray="3 4" opacity="0.65" {}
            circle cx="90" cy="48" r="22" fill="none" stroke="#b01e24" stroke-width="1" opacity="0.45" {}

            // Hill contour
            path d="M 8 198 Q 90 156 172 198 L 172 214 L 8 214 Z" fill="url(#wku-hill-grad)" {}
            path d="M 8 198 Q 90 156 172 198" fill="none" stroke="#b01e24" stroke-width="2" {}

            // Guthrie Bell Tower spire & cupola
            line x1="90" y1="14" x2="90" y2="28" stroke="#b01e24" stroke-width="2.2" stroke-linecap="round" {}
            path d="M 90 26 L 78 52 L 102 52 Z" fill="#b01e24" fill-opacity="0.16" stroke="#b01e24" stroke-width="1.8" stroke-linejoin="round" {}

            // Belfry lantern with bell arches
            rect x="75" y="52" width="30" height="28" rx="1.5" fill="none" stroke="#b01e24" stroke-width="1.8" {}
            path d="M 81 80 L 81 62 Q 85.5 56 90 62 L 90 80" fill="none" stroke="#c4953a" stroke-width="1.5" {}
            path d="M 90 80 L 90 62 Q 94.5 56 99 62 L 99 80" fill="none" stroke="#c4953a" stroke-width="1.5" {}

            // Cornice & clock face tier
            line x1="70" y1="80" x2="110" y2="80" stroke="#b01e24" stroke-width="2.2" {}
            rect x="73" y="80" width="34" height="32" fill="none" stroke="#b01e24" stroke-width="1.8" {}
            circle cx="90" cy="96" r="9.5" fill="#fffaf3" stroke="#b01e24" stroke-width="1.6" {}
            line x1="90" y1="96" x2="90" y2="90" stroke="#b01e24" stroke-width="1.6" stroke-linecap="round" {}
            line x1="90" y1="96" x2="95" y2="96" stroke="#c4953a" stroke-width="1.6" stroke-linecap="round" {}

            // Limestone shaft & base piers
            rect x="71" y="112" width="38" height="64" fill="none" stroke="#b01e24" stroke-width="1.8" {}
            line x1="81" y1="118" x2="81" y2="170" stroke="#c4953a" stroke-width="1.2" opacity="0.7" {}
            line x1="90" y1="118" x2="90" y2="170" stroke="#c4953a" stroke-width="1.2" opacity="0.7" {}
            line x1="99" y1="118" x2="99" y2="170" stroke="#c4953a" stroke-width="1.2" opacity="0.7" {}

            // Steps ascending the Hill
            rect x="64" y="176" width="52" height="8" fill="#b01e24" fill-opacity="0.14" stroke="#b01e24" stroke-width="1.6" {}
            rect x="56" y="184" width="68" height="7" fill="#b01e24" fill-opacity="0.1" stroke="#b01e24" stroke-width="1.4" {}
        }
    }
}

pub fn render_wku_page() -> Markup {
    html! {
        div class="wrap portrait-wrap wku-page" {
            header class="wku-hero-banner" {
                div class="wku-hero-copy" {
                    p class="wku-kicker" { "WESTERN KENTUCKY UNIVERSITY · 2012 TO 2018 · BOWLING GREEN, KY" }
                    h1 { "Climbing the Hill beneath the Bell Tower." }
                    div class="portrait-deck" {
                        p {
                            "Leaving a dark country road in Tennessee and climbing the Hill in Bowling Green changed everything. Beneath the chimes of the Guthrie Bell Tower and the spirit of Big Red, I earned my B.S. in Chemistry and Biology with Honors (2016) and my M.S. in Chemistry (2018), carrying Dad's Ballentine surname on every degree and peer-reviewed paper."
                        }
                    }
                    div class="wku-crest-pills" aria-label="Western Kentucky University milestones" {
                        span class="wku-pill is-crimson" { "B.S. Chemistry & Biology · Honors (2016)" }
                        span class="wku-pill" { "M.S. Chemistry · Nanomaterials (2018)" }
                        span class="wku-pill" { "Guthrie Bell Tower · Big Red Spirit" }
                        span class="wku-pill" { "Michael Drake Ballentine" }
                    }
                }
                div class="wku-hero-emblem" aria-hidden="true" {
                    (render_bell_tower_svg())
                    span class="wku-emblem-caption" { "GUTHRIE BELL TOWER · ON THE HILL" }
                }
            }

            // Story beats: Climbing the Hill, Big Red, Dad's Name
            section class="wku-story-section" aria-labelledby="wku-hill-story-heading" {
                p class="wku-kicker" { "ON THE HILL · SIX YEARS OF RIGOR" }
                h2 id="wku-hill-story-heading" { "From Red Tuttle Rd to the top of the Hill." }
                div class="wku-story-grid" {
                    article class="wku-story-card" {
                        p class="wku-card-tag" { "01 · CLIMBING THE HILL" }
                        h3 { "Every walk up the Hill built endurance." }
                        p {
                            "At Western Kentucky University, climbing the Hill is not a metaphor. You walk it in August humidity, winter wind, and late nights coming back from the chemistry building while the Guthrie Bell Tower marks the hour across Bowling Green."
                        }
                        p {
                            "I stayed on the line at Taco Bell after moving to Bowling Green for college, balanced shift leadership with organic and inorganic labs, and learned how to turn grit from the farm into scientific discipline."
                        }
                    }
                    article class="wku-story-card" {
                        p class="wku-card-tag" { "02 · BIG RED & BECOMING DRAKE" }
                        h3 { "Support gave relentless effort room to compound." }
                        p {
                            "Big Red spirit runs through every family photo from those years, from my red WKU shirts on the porch on Red Tuttle Rd to graduation day outside E.A. Diddle Arena."
                        }
                        p {
                            "In graduate school, being diagnosed with autism and ADHD and supported with quiet rooms and time to think deeply unlocked my best research. Instead of masking how my mind worked, I aimed it straight at nanoscale chemistry."
                        }
                    }
                    article class="wku-story-card is-crimson" {
                        p class="wku-card-tag" { "03 · CARRYING DAD'S SURNAME" }
                        h3 { "Michael Drake Ballentine on every degree and paper." }
                        p {
                            "On December 3, 2007, Russell Ballentine officially adopted my brother and me. From age thirteen until marrying Devin in 2018, I went by Michael Drake Ballentine."
                        }
                        p {
                            "Every WKU Honors certificate, my 2018 Master's thesis in TopSCHOLAR, and my 2019 peer-reviewed Beilstein paper carry his surname in permanent record. Dad stood right beside me in Bowling Green when I crossed the stage."
                        }
                    }
                }
            }

            // Authentic WKU Photo Keepsake Gallery
            section class="wku-gallery-section" aria-labelledby="wku-gallery-heading" {
                p class="wku-kicker" { "AUTHENTIC WKU KEEPSAKES · MAY 2016" }
                h2 id="wku-gallery-heading" { "Family on the Hill: WKU Class of 2016." }
                p class="wku-gallery-lead" {
                    "Every milestone on the Hill belonged to the people who stood behind me from Red Tuttle Rd to Bowling Green."
                }
                div class="wku-full-gallery" {
                    figure class="wku-photo-frame is-wide" {
                        img
                            src="/images/wku-grad-dad-mom-2016.jpg"
                            alt="Dad Russell Ballentine, Michael Drake Stapleton in his WKU cap, gown, and Honors stole holding a red WKU Class of 2016 banner, and Mom outside E.A. Diddle Arena in May 2016"
                            loading="eager";
                        figcaption {
                            "May 14, 2016 outside E.A. Diddle Arena: Dad, me holding the red WKU Class of 2016 banner, and Mom after commencement."
                        }
                    }
                    figure class="wku-photo-frame is-wide" {
                        img
                            src="/images/wku-grad-granny-brother-2016.jpg"
                            alt="Michael Drake Stapleton in his WKU graduation regalia with his brother and Granny holding a red WKU Class of 2016 banner on campus in May 2016"
                            decoding="async";
                        figcaption {
                            "May 14, 2016 on WKU's campus: my brother, me in my Honors regalia, and Granny holding the crimson Class of 2016 banner."
                        }
                    }
                    figure class="wku-photo-frame is-portrait" {
                        img
                            src="/images/drake-and-mom-graduation.jpg"
                            alt="Michael Drake Stapleton and Mom holding his Western Kentucky University Honors College certificate in May 2016"
                            decoding="async";
                        figcaption {
                            "May 2016: holding my Western Kentucky University Honors College diploma beside Mom."
                        }
                    }
                    figure class="wku-photo-frame is-portrait" {
                        img
                            src="/images/wku-grad-dad-honors-2016.jpg"
                            alt="Michael Drake Stapleton holding his Western Kentucky University Honors College diploma beside Dad Russell Ballentine in May 2016"
                            decoding="async";
                        figcaption {
                            "May 2016: standing beside Dad with the WKU Honors College diploma carrying his Ballentine surname."
                        }
                    }
                    figure class="wku-photo-frame is-full" {
                        img
                            src="/images/wku-diddle-arena-2016.jpg"
                            alt="Inside E.A. Diddle Arena at Western Kentucky University Commencement in May 2016 with crimson WKU banners and Big Red spirit"
                            decoding="async";
                        figcaption {
                            "Inside E.A. Diddle Arena on May 14, 2016 beneath the crimson WKU college banners and RedZone stands."
                        }
                    }
                }
            }

            // Verified Chemistry & Nanomaterials Record
            section class="wku-research-section" aria-labelledby="wku-research-heading" {
                p class="wku-kicker" { "GRADUATE RESEARCH · DEPARTMENT OF CHEMISTRY · 2016 TO 2018" }
                h2 id="wku-research-heading" { "Inorganic nanomaterials under Dr. Lawrence J. Hill." }
                p class="wku-research-intro" {
                    "After graduating with Honors in Chemistry and Biology (3.2 GPA) in May 2016, I stayed on the Hill for my M.S. in Chemistry (2018) under Dr. Lawrence J. Hill. "
                    (render_his_words("The physics of surfaces remains universal across every scale.", false))
                }
                div class="wku-research-grid" {
                    article class="wku-research-card" {
                        h3 { "01 / CdSe@CdS Dot-in-Rod Heterostructures" }
                        p {
                            "Synthesized colloidal cadmium selenide (CdSe) quantum dot core seeds and grew anisotropic wurtzite cadmium sulfide (CdS) nanorods around the cores to form quasi-type-II heterostructures for charge separation."
                        }
                    }
                    article class="wku-research-card" {
                        h3 { "02 / [BMIM]Tf2N Ionic Liquid Matrix" }
                        p {
                            "Used room-temperature imidazolium ionic liquid ([BMIM]Tf2N) simultaneously as solvent, electrostatic ligand, and reducing agent for noble metal deposition without added surfactants."
                        }
                    }
                    article class="wku-research-card" {
                        h3 { "03 / Site-Selective Platinum Deposition & Spectroscopy" }
                        p {
                            "Deposited platinum, gold, and silver nanoparticles onto semiconductor nanorod tips, verified via TEM, PXRD, and photoluminescence quenching, outperforming organic-solvent controls in photocatalytic methylene blue degradation."
                        }
                    }
                    article class="wku-research-card" {
                        h3 { "04 / ACS National Meeting & Published Record" }
                        p {
                            "Presented the research at the American Chemical Society (ACS) National Meeting, archived the 2018 thesis in WKU TopSCHOLAR (thesis 2101), and published in the Beilstein Journal of Nanotechnology (2019, 10:718-724, PMID 30931213)."
                        }
                    }
                }
                div class="wku-paper-links" {
                    a href="https://digitalcommons.wku.edu/theses/2101/" target="_blank" rel="noopener noreferrer" class="portrait-link" {
                        "Read 2018 M.S. Thesis (WKU TopSCHOLAR) ->"
                    }
                    a href="https://pubmed.ncbi.nlm.nih.gov/30931213/" target="_blank" rel="noopener noreferrer" class="portrait-link quiet" {
                        "Read 2019 Beilstein Paper (PubMed PMID 30931213) ->"
                    }
                    a href="/scholar" class="portrait-link quiet" {
                        "Open Full Scholar Record ->"
                    }
                }
            }

            div class="portrait-actions" {
                a href="/" class="portrait-link" { "Return to Home" }
                a href="/dad" class="portrait-link quiet" { "Dad Memorial (Russell Ballentine)" }
                a href="/path" class="portrait-link quiet" { "Read Full Career Path" }
            }
        }
    }
}
