use maud::{html, Markup};

pub fn render_telemetry_bar() -> Markup {
    html! {
        aside class="telemetry-bar" aria-label="Grace Blackwell Silicon Baseline" {
            div class="telemetry-inner" {
                span class="telemetry-pulse" aria-hidden="true" {}
                span class="telemetry-node" { "NODE: DGX SPARK (GB10)" }
                span class="telemetry-sep" aria-hidden="true" { "·" }
                span class="telemetry-stat" {
                    "RAM: "
                    strong class="tabular-nums" { "124,608 MB UNIFIED" }
                }
                span class="telemetry-sep" aria-hidden="true" { "·" }
                span class="telemetry-stat" {
                    "STATE: "
                    strong { "VERIFIED STATIC BUILD" }
                }
            }
        }
    }
}
