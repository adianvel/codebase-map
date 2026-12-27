//! Palette checks against the embedded report template. The example report
//! matches the template, so these edits are what make the rule fire.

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
fn a_changed_palette_value_is_reported() {
    let html = example_html().replacen("--canvas: #f6f7f9;", "--canvas: #000000;", 1);
    let errors = errors_for(html);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("sets --canvas") && e.contains("#000000")),
        "{errors:?}"
    );
}

#[test]
fn a_missing_palette_variable_is_reported() {
    let html = example_html().replacen("      --paper: #ffffff;\n", "", 1);
    let errors = errors_for(html);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("missing palette variable --paper")),
        "{errors:?}"
    );
}
