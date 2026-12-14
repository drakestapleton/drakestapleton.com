use maud::{html, Markup};

pub fn render_telemetry_bar() -> Markup {
    html! {
        aside class="telemetry-bar" aria-label="Recorded DGX Spark GB10 measurements" {
            div class="telemetry-inner" {
                span class="telemetry-node" { "RECORDED · DGX SPARK GB10" }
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
                span class="telemetry-stat" {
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

#[cfg(test)]
mod tests {
    #[test]
    fn a_fixed_baseline_is_identified_as_recorded() {
        let html = super::render_telemetry_bar().into_string();
        assert!(html.contains("aria-label=\"Recorded DGX Spark GB10 measurements\""));
        assert!(html.contains("RECORDED · DGX SPARK GB10"));
        assert!(!html.contains("telemetry-pulse"));
        assert!(!html.to_lowercase().contains("live"));
    }
}
