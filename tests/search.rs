//! A search control is required once the index has more than ten concepts.
//! The example stylesheet mentions `.search` and has six concepts, so it does
//! not trip the rule until the index grows and the page still has no control.

use codebase_map::{verify_report, Contract, REQUIRED_FILES};
use serde_json::{json, Value};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/tiny-app/reports/codebase-map/tiny-app"
);

fn bundle_with(index: Value, html: String) -> Value {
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
    bundle.insert("architecture.html".into(), Value::String(html));
    Value::Object(bundle)
}

fn index_with_eleven_concepts() -> Value {
    let mut index: Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{EXAMPLE}/index.json")).unwrap())
            .unwrap();
    let concepts = index["concepts"].as_array_mut().unwrap();
    let template = concepts[0].clone();
    while concepts.len() < 11 {
        let mut extra = template.clone();
        extra["id"] = json!(format!("concept-extra-{}", concepts.len()));
        extra["name"] = json!(format!("Extra {}", concepts.len()));
        concepts.push(extra);
    }
    index
}

#[test]
fn more_than_ten_concepts_without_a_search_control_is_reported() {
    let errors = verify_report(
        &bundle_with(
            index_with_eleven_concepts(),
            std::fs::read_to_string(format!("{EXAMPLE}/architecture.html")).unwrap(),
        ),
        &Contract::embedded(),
    );
    assert!(
        errors.iter().any(|e| e.contains("no search control")),
        "{errors:?}"
    );
}

#[test]
fn a_search_input_satisfies_the_control_rule() {
    let html = std::fs::read_to_string(format!("{EXAMPLE}/architecture.html"))
        .unwrap()
        .replacen(
            "</style>",
            "</style><input type=\"search\" aria-label=\"search\">",
            1,
        );
    let errors = verify_report(
        &bundle_with(index_with_eleven_concepts(), html),
        &Contract::embedded(),
    );
    assert!(
        errors.iter().all(|e| !e.contains("no search control")),
        "{errors:?}"
    );
}
