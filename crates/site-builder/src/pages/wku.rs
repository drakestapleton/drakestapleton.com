use maud::{html, Markup};
use crate::components::voicemark::render_his_words;

pub fn render_wku_page() -> Markup {
    html! {
        div class="wku-page-shell" {
            // Full-bleed WKU Hill cinematic hero
            section class="act-cinema-stage is-wku is-subpage-hero" aria-labelledby="wku-page-heading" {
                img
                    src="/images/wku-hill-campus.jpg"
                    alt="Western Kentucky University Hill in golden autumn light with Cherry Hall, Guthrie Bell Tower, pink cherry blossoms, crimson fall leaves, and two white squirrels"
                    class="cinema-stage-bg"
                    loading="eager"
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
                            "WESTERN KENTUCKY UNIVERSITY · 2012 TO 2018 · BOWLING GREEN, KY"
                        }
                        h1 id="wku-page-heading" class="cinema-title" {
                            "Climbing the Hill beneath the Bell Tower."
                        }
                        p class="cinema-lead" {
                            "Leaving a dark country road in Tennessee and climbing the Hill in Bowling Green changed everything. Through golden autumn leaves, pink cherry blossoms, white squirrels darting across the brick walks, the chimes of the Guthrie Bell Tower, and Big Red spirit, I earned my Honors B.S. in Chemistry and Biology (2016) and M.S. in Chemistry (2018), carrying Dad's Ballentine surname on every degree and peer-reviewed paper."
                        }
                        div class="cinema-pills" aria-label="Western Kentucky University milestones" {
                            span class="cinema-pill is-crimson" { "B.S. Chemistry & Biology · Honors (2016)" }
                            span class="cinema-pill" { "M.S. Chemistry · Nanomaterials (2018)" }
                            span class="cinema-pill" { "Guthrie Bell Tower · Big Red · White Squirrels" }
                            span class="cinema-pill" { "Michael Drake Ballentine" }
                        }
                    }
                }
            }

            div class="wrap portrait-wrap wku-page" {
                // Story beats: Climbing the Hill, Big Red, Dad's Name
                section class="wku-story-section" aria-labelledby="wku-hill-story-heading" {
                    p class="wku-kicker" { "ON THE HILL · SIX YEARS OF RIGOR" }
                    h2 id="wku-hill-story-heading" { "From Red Tuttle Rd to the top of the Hill." }
                    div class="wku-story-grid" {
                        article class="wku-story-card" {
                            p class="wku-card-tag" { "01 · CLIMBING THE HILL" }
                            h3 { "Every walk up the Hill built endurance." }
                            p {
                                "At Western Kentucky University, climbing the Hill is not a metaphor. You walk it past white squirrels on the stone walls, blooming cherry blossoms, and golden autumn trees while the Guthrie Bell Tower marks the hour across Bowling Green."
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
                        figure class="wku-photo-frame is-portrait" {
                            img
                                src="/images/wku-hoodie-lost-river-cave-2016.jpg"
                                alt="Michael Drake wearing a crimson Western Kentucky Hilltoppers hoodie with Summer beneath the stone arch and waterwheel at Lost River Cave in Bowling Green, Kentucky"
                                decoding="async";
                            figcaption {
                                "November 2016 in Bowling Green: wearing my crimson Western Kentucky Hilltoppers hoodie with Summer at Lost River Cave."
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
                    div class="wku-full-gallery" aria-label="Inside the WKU nanomaterials laboratory" {
                        figure class="wku-photo-frame is-full" {
                            img
                                src="/images/wku-tem-nanorods-2018.jpg"
                                alt="Original transmission electron micrograph (20 nm scale bar) of high-aspect-ratio CdSe@CdS semiconductor nanorods decorated with dark platinum nanoparticles from April 2018"
                                decoding="async";
                            figcaption {
                                "April 2018 original TEM micrograph (20 nm scale bar): colloidal CdSe@CdS nanorods decorated with catalytic platinum nanoparticles."
                            }
                        }
                        figure class="wku-photo-frame is-wide" {
                            img
                                src="/images/wku-qd-amber-glow-2018.jpg"
                                alt="50 mL Pyrex beaker of colloidal quantum dots glowing fiery amber and gold on a dark laboratory stir plate in June 2018"
                                decoding="async";
                            figcaption {
                                "June 2018: 50 mL Pyrex beaker of colloidal quantum dots glowing fiery amber on the lab hotplate."
                            }
                        }
                        figure class="wku-photo-frame is-portrait" {
                            img
                                src="/images/wku-qd-red-uv-2018.jpg"
                                alt="Clamped Pyrex beaker filled with colloidal quantum dots glowing vibrant neon red under a Newport UV arc lamp in June 2018"
                                decoding="async";
                            figcaption {
                                "June 2018: colloidal quantum dots glowing neon red under the Newport 62030 UV arc lamp."
                            }
                        }
                        figure class="wku-photo-frame is-portrait" {
                            img
                                src="/images/wku-schlenk-hood-2018.jpg"
                                alt="WKU chemistry fume hood with Chemglass Schlenk manifold, reflux condenser, septum-capped round-bottom flask in a heating mantle, and thermocouple controller in June 2018"
                                decoding="async";
                            figcaption {
                                "June 2018 WKU fume hood: Chemglass Schlenk line, reflux condenser, heating mantle, and inert-atmosphere reaction flask."
                            }
                        }
                        figure class="wku-photo-frame is-portrait" {
                            img
                                src="/images/wku-blue-uv-cuvette-2018.jpg"
                                alt="Quartz cuvette clamped inside an optical fluorescence and photocatalysis rig glowing intense electric blue under UV excitation in June 2018"
                                decoding="async";
                            figcaption {
                                "June 2018 optical bench: quartz cuvette clamped under intense electric-blue UV excitation during photocatalysis measurements."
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
}
