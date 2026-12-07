use maud::{html, Markup};

pub fn render_not_found_page() -> Markup {
    html! {
        div class="not-found-page container reading-width" style="padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "404 NOT FOUND" }
                h1 { "Page Directory" }
                p class="section-desc" {
                    "The requested path does not exist. Choose a verified route from the directory below."
                }
            }
            nav class="not-found-links" aria-label="Site directory" {
                ul class="links-list" {
                    li { a href="/" { "Identity (Home)" } }
                    li { a href="/path" { "AI Architect Career Path" } }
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
                    li { a href="/interest" { "Start a Conversation" } }
                }
            }
        }
    }
}
