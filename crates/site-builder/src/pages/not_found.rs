use maud::{html, Markup};

pub fn render_not_found_page() -> Markup {
    html! {
        div class="not-found-page container reading-width" style="padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "404 · OFF THE ROAD" }
                h1 { "Page Directory" }
                p class="section-desc" {
                    "That path does not exist here. Pick any verified road from the directory below to get back under the streetlight."
                }
            }
            nav class="not-found-links" aria-label="Site directory" {
                ul class="links-list" {
                    li { a href="/" { "Home: From Red Tuttle Rd to the Moon and Back" } }
                    li { a href="/path" { "Career & Life Path (Red Tuttle Rd to 3M Product Engineer)" } }
                    li { a href="/what-i-learned" { "What I Learned" } }
                    li { a href="/dad" { "My Dad Was My Rock (Russell Ballentine Memorial)" } }
                    li { a href="/scholar" { "Scholar: Academic Work and Theories" } }
                    li { a href="/scholar/omega" { "The Omega Framework (12-Chapter Manuscript)" } }
                    li { a href="/software" { "AI Orchestration and Software" } }
                    li { a href="/evidence" { "Canonical Evidence Hub and Verified Claims" } }
                    li { a href="/atlas" { "Why Atlas Exists" } }
                    li { a href="/symphony" { "Atlas Symphony: Multi-Model Orchestration" } }
                    li { a href="/symphony/first" { "First Multi-Model Symphony Run" } }
                    li { a href="/symphony/workflow" { "Symphony Workflow and Command Tree" } }
                    li { a href="/symphony/map" { "Symphony Six-Track Orchestration Map" } }
                    li { a href="/works" { "Works and Publications Catalog" } }
                    li { a href="/research" { "LLM Inference Research" } }
                    li { a href="/aien" { "AIEN Sovereign Cognitive Architecture" } }
                    li { a href="/aegis" { "AEGIS Defensive Extension" } }
                    li { a href="https://x.com/drakestapleton" target="_blank" rel="me noopener noreferrer" { "Reach me on X (@drakestapleton)" } }
                }
            }
        }
    }
}
