use maud::{html, Markup};
use crate::components::voicemark::render_his_words;

pub fn render_what_i_learned_page() -> Markup {
    html! {
        div class="container reading-width" style="padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "BEDROCK TRUTH · LESSONS FROM THE FLOOR & THE LAB" }
                h1 { "What I Learned" }
                p class="section-desc" {
                    "What a dark country road in Tennessee, a chemistry bench, a factory floor, and a compiler taught me about how reality actually works."
                }
            }

            div class="prose" {
                p {
                    "I have always been the stubborn kid who pokes the box to see what is really inside, and who keeps asking why after everyone else wants to change the subject. Autism and ADHD never taught me how to nod politely at fake authority or pretend something works when it does not. I dig until I hit bedrock truth."
                }

                p {
                    "Physical engineering reinforced that instinct fast. Reality does not negotiate. If a reactor climbs toward overpressure, if a seal fails, or if a batch drifts out of spec, no title and no slide deck fixes the outcome. You measure what is actually happening, listen to the person closest to the line, isolate the failure mode, and fix the root cause."
                }

                (render_his_words("Somehow I just keep finding the strength, or rather the stubbornness, to keep going.", true))

                h2 style="font-family: var(--display); margin-top: 36px;" { "How I Work Now" }
                ul class="links-list" style="margin-top: 16px;" {
                    li {
                        strong { "Poke the Box Until You Hit Bedrock: " }
                        "Never take a black box, a passing unit mock, or a confident claim on faith. Open it up, run it directly on physical silicon, measure execution time and resident memory, and watch where it breaks."
                    }
                    li {
                        strong { "Never Pretend Something Works When It Does Not: " }
                        "Fake authority hides behind polished language and closed doors. If a test has not run, mark it NOT_RUN. If a theory has an open gap, print the gap right next to the math. Plain truth moves faster than theater."
                    }
                    li {
                        strong { "Respect the Person Closest to the Work: " }
                        "From Red Tuttle Rd to the Taco Bell line, from Soudal to 3M, the operators doing the work every day spot drift long before a dashboard does. Show up, carry the work beside them, and listen."
                    }
                    li {
                        strong { "Cut Out Hidden Layers and Unneeded Tax: " }
                        "Heavy dynamic interpreters and fragile glue layers create silent failure modes and dependency decay. Compile critical systems directly to native machine code, and keep secrets off disk inside a hardware TPM 2.0 or Secure Enclave vault."
                    }
                    li {
                        strong { "Leave the Light On for the Next Person: " }
                        "Papa paid to put a streetlight on Red Tuttle Rd so his grandsons could walk safely in the dark. Mom and Dad gave everything they had so I could climb. Gratitude moves forward: protect the team, share what works, and leave solid ground for whoever walks the road next."
                    }
                }
            }

            div class="portrait-actions" style="margin-top: 48px;" {
                a class="portrait-link" href="/path" { "Read Career & Life Path" }
                a class="portrait-link quiet" href="/dad" { "Dad Memorial" }
                a class="portrait-link quiet" href="/evidence" { "Inspect Evidence Hub" }
                a class="portrait-link quiet" href="/" { "Return Home" }
            }
        }
    }
}
