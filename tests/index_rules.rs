//! Index rules the example report already satisfies: file kind, evidence,
//! and flow steps. Each test breaks one of them.

use codebase_map::{verify_report, Contract, REQUIRED_FILES};
use serde_json::{json, Value};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/tiny-app/reports/codebase-map/tiny-app"
);

fn errors_for_index(index: Value) -> Vec<String> {
    let mut bundle: serde_json::Map<String, Value> = REQUIRED_FILES
        .iter()
        .map(|name| {
            (
                name.to_string(),
                Value::String(std::fs::read_to_string(format!("{EXAMPLE}/{name}")).unwrap()),
            )
        })
        .collect();
    bundle.insert("index.json".into(), Value::String(index.to_string()));
    verify_report(&Value::Object(bundle), &Contract::embedded())
}

fn example_index() -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{EXAMPLE}/index.json")).unwrap())
        .unwrap()
}

#[test]
fn a_file_kind_outside_the_list_is_reported() {
    let mut index = example_index();
    index["files"][0]["kind"] = json!("blob");
    let errors = errors_for_index(index);
    assert!(
        errors
            .iter()
            .any(|e| { e.contains("index.json.files[0].kind") && e.contains("got \"blob\"") }),
        "{errors:?}"
    );
}

#[test]
fn empty_evidence_is_reported() {
    let mut index = example_index();
    index["concepts"][0]["evidence"] = json!([]);
    let errors = errors_for_index(index);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("index.json.concepts[0].evidence is empty")),
        "{errors:?}"
    );
}

#[test]
fn a_flow_step_must_be_a_concept_id() {
    let mut index = example_index();
    index["flows"][0]["steps"][0] = json!("missing-concept");
    let errors = errors_for_index(index);
    assert!(
        errors.iter().any(|e| {
            e.contains("index.json.flows[0].steps[0]") && e.contains("missing-concept")
        }),
        "{errors:?}"
    );
}
