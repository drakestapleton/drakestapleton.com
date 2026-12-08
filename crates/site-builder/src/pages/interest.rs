use maud::{html, Markup};

pub fn render_interest_page() -> Markup {
    html! {
        div class="container reading-width interest-page" style="padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "COMMUNICATION AND INQUIRY" }
                h1 { "Start a Conversation" }
                p class="section-desc" {
                    "Leave Drake Stapleton a note regarding systems architecture, inference research, or verified engineering collaboration."
                }
            }

            section id="interest-received-banner" class="interest-received" hidden="" role="status" aria-live="polite" tabindex="-1" style="margin-bottom: 32px;" {
                p class="eyebrow" { "MESSAGE RECEIVED" }
                h2 { "Thank you for reaching out" }
                p {
                    "Your note has been submitted. Drake reads every inquiry directly and follows up when available."
                }
            }

            div class="prose" style="margin-bottom: 32px;" {
                p {
                    "I welcome conversations with operators, architects, and builders working on physical engineering, compiled runtimes, hardware-bound security, or accountable AI orchestration."
                }
            }

            form action="https://formsubmit.co/drake@aienos.com" method="POST" class="interest-form" aria-labelledby="interest-form-heading" {
                h2 id="interest-form-heading" class="interest-card-label" { "DIRECT NOTE TO DRAKE STAPLETON" }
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
                        "I understand this message is delivered directly to Drake Stapleton for personal reply and involves zero site analytics or ad trackers."
                    }
                }

                button type="submit" { "Send Message" }
            }
        }
    }
}
