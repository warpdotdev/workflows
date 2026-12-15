//! Every `{{placeholder}}` used in a workflow command must be declared in its arguments.

use std::collections::BTreeSet;
use warp_workflows::workflows;

/// Returns the names inside `{{name}}` placeholders. Bash array expansions
/// such as `${{name}[@]}` are not placeholders and are skipped.
fn placeholders(command: &str) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    let mut rest = command;
    while let Some(start) = rest.find("{{") {
        let after_dollar = rest[..start].ends_with('$');
        let after = &rest[start + 2..];
        if after_dollar || after.starts_with('{') {
            rest = after;
            continue;
        }
        match after.find("}}") {
            Some(end) => {
                names.insert(after[..end].trim());
                rest = &after[end + 2..];
            }
            None => break,
        }
    }
    names
}

#[test]
fn all_command_placeholders_are_declared_arguments() {
    let mut failures = Vec::new();
    for workflow in workflows() {
        let declared: BTreeSet<&str> = workflow.arguments().iter().map(|a| a.name()).collect();
        let missing: Vec<_> = placeholders(workflow.command())
            .difference(&declared)
            .copied()
            .collect();
        if !missing.is_empty() {
            failures.push(format!("{}: undeclared {missing:?}", workflow.name()));
        }
    }
    assert!(
        failures.is_empty(),
        "placeholders missing from `arguments`:\n{}",
        failures.join("\n")
    );
}
