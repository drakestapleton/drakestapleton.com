use maud::{html, Markup};
use crate::components::voicemark::render_his_words;

pub fn render_footer() -> Markup {
    html! {
        footer class="site-footer" {
            div class="site-footer-inner" {
                div class="site-footer-identity" {
                    p class="site-footer-name" { "Michael Drake Stapleton" }
                    p class="site-footer-line" { "From Red Tuttle Rd to the Moon and Back · 3M Engineer since 2024 · Springfield, Missouri." }
                    p class="site-footer-line" { "Zero-ask pledge: nothing for sale, no login, no email wall, no cookies, no trackers." }
                    p class="site-footer-line" {
                        (render_his_words("My own words, spoken aloud.", false))
                        " Everything else was drafted with AI tools under my direction and kept only with my approval."
                    }
                    div class="site-footer-surfaces" aria-label="My Other Websites" {
                        span class="footer-websites-label" { "My Other Websites:" }
                        a href="https://www.aienos.com/" target="_blank" rel="noopener noreferrer" { "aienos.com" }
                        a href="https://interplane.io/" target="_blank" rel="noopener noreferrer" { "interplane.io" }
                        a href="https://hopbot.org/" target="_blank" rel="noopener noreferrer" { "hopbot.org" }
                        a href="https://github.com/drakestapleton" target="_blank" rel="me noopener noreferrer" { "github.com/drakestapleton" }
                        a href="https://x.com/drakestapleton" target="_blank" rel="noopener noreferrer" { "x.com/drakestapleton" }
                        a href="/llms.txt" { "llms.txt" }
                    }
                }
                nav class="site-footer-links" aria-label="Explore the site" {
                    a href="/" { "Identity" }
                    a href="/works/" { "Works" }
                    a href="/scholar/" { "Scholar" }
                    a href="/wku/" { "WKU" }
                    a href="/dad/" { "Dad" }
                    a href="/evidence/" { "Evidence" }
                    a href="/atlas/" { "Atlas" }
                    a href="/aegis/" { "AEGIS" }
                    a href="https://x.com/drakestapleton" target="_blank" rel="me noopener noreferrer" { "X (@drakestapleton)" }
                }
            }
        }
    }
}
