use maud::{html, Markup};

pub fn render_interest_page() -> Markup {
    html! {
        div class="container reading-width interest-page" style="padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "SAY HELLO · TWITTER / X" }
                h1 { "Find me on Twitter." }
                p class="section-desc" {
                    "No contact form, no login, no email list, and zero trackers. The fastest way to reach me about chemistry, manufacturing, open-source compilers, or local AI systems is right on Twitter."
                }
            }

            section class="interest-form" aria-labelledby="twitter-direct-heading" {
                p class="interest-card-label" id="twitter-direct-heading" { "DIRECT CHANNEL · ZERO TRACKERS" }
                p style="margin: 0 0 18px; color: var(--ink-secondary); font-size: 16px; line-height: 1.65;" {
                    "Message me or reply directly at @drakestapleton. Nothing is for sale here, just an open notebook and real engineering conversations."
                }
                div class="hero-actions" {
                    a href="https://x.com/drakestapleton" target="_blank" rel="noopener noreferrer" class="btn btn-primary is-warm" {
                        "Open Twitter (@drakestapleton) ->"
                    }
                    a href="/" class="btn btn-secondary" {
                        "Return to Home"
                    }
                }
            }
        }
    }
}
