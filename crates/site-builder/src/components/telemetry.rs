use maud::{html, Markup};

pub fn render_telemetry_bar() -> Markup {
    html! {
        aside class="telemetry-bar" aria-label="Live Silicon Instrument Baseline" {
            div class="telemetry-inner" {
                span class="telemetry-pulse" aria-hidden="true" {}
                span class="telemetry-node" { "DGX SPARK GB10" }
                span class="telemetry-sep" aria-hidden="true" { "|" }
                span class="telemetry-stat" {
                    "CAPSULES: "
                    strong class="tabular-nums" { "633 OMSC01 .omp" }
                }
                span class="telemetry-sep" aria-hidden="true" { "|" }
                span class="telemetry-stat" {
                    "SM121: "
                    strong class="tabular-nums" { "991.23 TFLOP/s" }
                }
                span class="telemetry-sep" aria-hidden="true" { "|" }
                span class="telemetry-stat is-phosphor" {
                    "REFLEX: "
                    strong class="tabular-nums" { "5.8 microseconds p50" }
                }
                span class="telemetry-sep" aria-hidden="true" { "|" }
                span class="telemetry-stat is-indigo" {
                    "FLOOR: "
                    strong { "0 SORRY · XID_DELTA=0" }
                }
            }
        }
    }
}
