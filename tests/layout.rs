//! Layout rules of the Report Verifier that the example report does not trip:
//! a detached edge, an edge through a node, and two footprints on one spot.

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
fn an_edge_away_from_every_node_is_not_attached() {
    let html = example_html().replacen(r#"d="M186 120 H234""#, r#"d="M10 10 H40""#, 1);
    let errors = errors_for(html);
    assert!(
        errors.iter().any(|e| e.contains("not attached")),
        "{errors:?}"
    );
}

#[test]
fn an_edge_through_a_footprint_is_reported() {
    let html = example_html().replacen(r#"d="M186 120 H234""#, r#"d="M80 120 H700""#, 1);
    let errors = errors_for(html);
    assert!(
        errors.iter().any(|e| e.contains("runs through the node")),
        "{errors:?}"
    );
}

#[test]
fn two_tiles_on_the_same_spot_overlap() {
    let html = example_html().replacen(r#"x="270" y="90""#, r#"x="90" y="90""#, 1);
    let errors = errors_for(html);
    assert!(errors.iter().any(|e| e.contains("overlap")), "{errors:?}");
}
