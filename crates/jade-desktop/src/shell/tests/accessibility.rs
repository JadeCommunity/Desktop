//! The accessibility audit of the window on an open session with a finished turn (T-0070, T-0072).

use rune::A11yIssue;

use super::runtime_with;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// The key that `rune-kit` gives the editor inside a field. The sidebar's search field has it too.
const FIELD_EDITOR: &str = "input";

/// The role of the editor of a field that takes one line.
const SINGLE_LINE_EDITOR: &str = "text-input";

/// Whether `issue` is about the field of the composer, the only field of the window that takes several lines.
fn about_the_composer(issue: &A11yIssue) -> bool {
	return issue.key.as_deref() == Some(FIELD_EDITOR) && issue.role == "multiline-text-input"
		|| issue.key.as_deref().is_some_and(|key| return key.starts_with("composer"));
}

/// Whether `issue` is about the search field of the sidebar, the only field of the window that takes one line.
fn about_the_search_field(issue: &A11yIssue) -> bool {
	return issue.key.as_deref() == Some(FIELD_EDITOR) && issue.role == SINGLE_LINE_EDITOR
		|| issue.key.as_deref().is_some_and(|key| return key.starts_with("search"));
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

#[test]
fn accessibility_audit_reports_nothing_for_the_pages_of_the_settings_window() {
	let issues = |state: ShellState| {
		return runtime_with(state)
			.a11y_audit()
			.iter()
			.map(|issue| return format!("{issue:?}"))
			.collect::<Vec<_>>();
	};

	let behind = issues(ShellState { settings_window: None, ..fixtures::settings_window() });

	for (page, state) in [
		("the Appearance page", fixtures::settings_appearance()),
		("the list of plugins", fixtures::settings_window()),
		("the page of Claude Code", fixtures::settings_plugin("claude-code")),
		("the page of Pi", fixtures::settings_plugin("pi")),
	] {
		// The choices of a setting are a `ChoiceGroup`, whose rows are 20 points tall in the view that starts a session
		// too. That component is left as it is here.
		let reported = issues(state)
			.into_iter()
			.filter(|issue| return !behind.contains(issue) && !issue.contains("radio-button"))
			.collect::<Vec<_>>();

		assert!(reported.is_empty(), "the audit reports on {page}: {reported:#?}");
	}
}

#[test]
fn accessibility_audit_reports_nothing_for_the_search_field() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let issues = runtime.a11y_audit();

	assert!(runtime.find("search").is_some(), "the sidebar has no search field");

	let reported: Vec<&A11yIssue> = issues.iter().filter(|issue| return about_the_search_field(issue)).collect();

	assert!(reported.is_empty(), "the audit reports {reported:#?}");
}
