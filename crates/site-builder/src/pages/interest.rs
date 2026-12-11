use maud::{html, Markup};

pub fn render_interest_page() -> Markup {
    html! {
        div class="container reading-width interest-page" style="padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "SAY HELLO · DIRECT LINE" }
                h1 { "Say Hello / Start a Conversation" }
                p class="section-desc" {
                    "Write directly to Michael Drake Stapleton about chemistry, manufacturing, local AI architecture, or simply to trade notes on what you are building."
                }
            }

            section id="interest-received-banner" class="interest-received" hidden="" role="status" aria-live="polite" tabindex="-1" style="margin-bottom: 32px;" {
                p class="eyebrow" { "DRAFT READY" }
                h2 { "Ready to send directly to Michael Drake Stapleton" }
                p id="interest-received-detail" {
                    "Your note is formatted below with zero third-party relays or trackers. Open it in your mail client or copy it directly."
                }
                div class="hero-actions" style="margin-top: 16px;" {
                    a id="interest-mailto-link" href="mailto:drake@aienos.com" class="btn btn-primary" { "Open in Email App" }
                    button type="button" id="interest-copy-note" class="btn btn-secondary" { "Copy Formatted Note" }
                }
            }

            div class="prose" style="margin-bottom: 32px;" {
                p {
                    "I am always glad to hear from operators, engineers, scientists, and curious builders working on physical manufacturing, compiled runtimes, hardware-bound security, or accountable AI systems. Nothing is for sale here and there are no mailing lists, just a real person reading his own mail."
                }
                p {
                    "Direct channels (zero trackers, zero third-party relays): "
                    a href="mailto:drake@aienos.com" { "drake@aienos.com" }
                    " · "
                    a href="https://x.com/drakestapleton" target="_blank" rel="noopener noreferrer" { "X @drakestapleton" }
                }
            }

            form action="mailto:drake@aienos.com" method="GET" id="interest-form" class="interest-form" aria-labelledby="interest-form-heading" {
                h2 id="interest-form-heading" class="interest-card-label" { "DIRECT NOTE TO MICHAEL DRAKE STAPLETON" }
                input type="hidden" name="_next" value="https://www.drakestapleton.com/interest?received=1";
                input type="hidden" name="_subject" value="New inquiry from drakestapleton.com";

                div class="interest-honeypot" aria-hidden="true" {
                    label for="interest-website" { "Leave this field blank" }
                    input type="text" id="interest-website" name="_honey" tabindex="-1" autocomplete="off";
                }

                div class="interest-fields" {
                    label for="interest-name" {
                        span { "Your Name (required)" }
                        input type="text" id="interest-name" name="name" autocomplete="name" enterkeyhint="next" required="";
                    }

                    label for="interest-email" {
                        span { "Your Email (required)" }
                        input type="email" id="interest-email" name="email" autocomplete="email" autocorrect="off" autocapitalize="none" spellcheck="false" enterkeyhint="next" required="";
                    }

                    label for="interest-message" {
                        span { "Message (required)" }
                        textarea id="interest-message" name="message" rows="5" required="" {}
                    }
                }

                details class="interest-more" {
                    summary { "Optional context: organization, project, or topic" }
                    div class="interest-fields" {
                        label for="interest-organization" {
                            span { "Organization or Team" }
                            input type="text" id="interest-organization" name="organization" autocomplete="organization";
                        }

                        label for="interest-topic" {
                            span { "Topic or Reference Route" }
                            input type="text" id="interest-topic" name="topic";
                        }
                    }
                }

                label class="interest-consent" for="interest-consent" {
                    input type="checkbox" id="interest-consent" name="consent" value="accepted" required="";
                    span {
                        "I understand this message opens directly for Michael Drake Stapleton for a personal reply and involves zero site analytics or ad trackers."
                    }
                }

                button type="submit" { "Send Message" }
            }
        }
    }
}
