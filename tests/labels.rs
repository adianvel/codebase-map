//! Edge and boundary labels the example report keeps clear of nodes and the
//! viewBox padding.

use codebase_map::{verify_report, Contract, REQUIRED_FILES};
use serde_json::Value;

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/tiny-app/reports/codebase-map/tiny-app"
);

fn errors_for(html: String) -> Vec<String> {
    let mut bundle: serde_json::Map<String, Value> = REQUIRED_FILES
        .iter()
        .map(|name| {
            (
                name.to_string(),
                Value::String(std::fs::read_to_string(format!("{EXAMPLE}/{name}")).unwrap()),
            )
        })
        .collect();
    bundle.insert("architecture.html".into(), Value::String(html));
    verify_report(&Value::Object(bundle), &Contract::embedded())
}

fn example_html() -> String {
    std::fs::read_to_string(format!("{EXAMPLE}/architecture.html")).unwrap()
}

#[test]
fn an_edge_label_on_a_tile_is_reported() {
    let html = example_html().replacen(
        r#"<text class="edge-label edge-label-focus" x="210" y="108" text-anchor="middle">id</text>"#,
        r#"<text class="edge-label edge-label-focus" x="120" y="140" text-anchor="middle">id</text>"#,
        1,
    );
    let errors = errors_for(html);
    assert!(
        errors.iter().any(|e| e.contains("sits on top of the node")),
        "{errors:?}"
    );
}

#[test]
fn a_label_in_the_margin_runs_past_the_view_box() {
    let html = example_html().replacen(
        r#"<text class="boundary-label" x="54" y="64">Request</text>"#,
        r#"<text class="boundary-label" x="2" y="8">Request</text>"#,
        1,
    );
    let errors = errors_for(html);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("runs past the viewBox padding")),
        "{errors:?}"
    );
}
