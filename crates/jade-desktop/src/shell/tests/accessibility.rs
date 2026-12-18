//! The accessibility audit of the window on an open session with a finished turn (T-0070).

use rune::A11yIssue;

use super::runtime_with;
use crate::shell::fixtures;

/// The key that `rune-kit` gives the editor inside a field. The sidebar's search field has it too.
const FIELD_EDITOR: &str = "input";

/// Whether `issue` is about the field of the composer, the only field of the window that takes several lines.
fn about_the_composer(issue: &A11yIssue) -> bool {
	return issue.key.as_deref() == Some(FIELD_EDITOR) && issue.role == "multiline-text-input"
		|| issue.key.as_deref().is_some_and(|key| return key.starts_with("composer"));
}

fn about_a_fold_line(issue: &A11yIssue) -> bool {
	return issue
		.key
		.as_deref()
		.is_some_and(|key| return key.starts_with("turn/") && key.ends_with("/fold"));
}

#[test]
fn accessibility_audit_reports_nothing_for_the_composer_or_the_fold_line() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let issues = runtime.a11y_audit();

	assert!(runtime.find("turn/prompt-1/fold").is_some(), "the finished turn has no fold line");
	assert!(runtime.find("composer/field").is_some(), "the composer is not drawn");

	let reported: Vec<&A11yIssue> = issues
		.iter()
		.filter(|issue| return about_the_composer(issue) || about_a_fold_line(issue))
		.collect();

	assert!(reported.is_empty(), "the audit reports {reported:#?}");
}
