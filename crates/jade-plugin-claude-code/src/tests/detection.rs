use crate::detection::OLDEST_SUPPORTED_VERSION;
use crate::detection::detect;

#[test]
fn the_version_comes_from_the_output_of_claude() {
	let detection = detect(Some("2.1.332 (Claude Code)\n"));

	assert_eq!(detection.version.as_deref(), Some("2.1.332"));
	assert_eq!(detection.update_hint, None);
}

#[test]
fn a_newer_version_is_supported() {
	assert_eq!(detect(Some("2.2.0 (Claude Code)")).update_hint, None);
	assert_eq!(detect(Some("3.0.0 (Claude Code)")).update_hint, None);
}

#[test]
fn a_version_older_than_the_oldest_supported_one_needs_an_update_and_the_hint_names_it() {
	let detection = detect(Some("2.1.331 (Claude Code)"));

	assert_eq!(detection.version.as_deref(), Some("2.1.331"));

	let hint = detection.update_hint.expect("a hint");

	assert!(hint.contains(&OLDEST_SUPPORTED_VERSION.to_string()), "{hint}");
	assert!(hint.contains("2.1.331"), "{hint}");
}

#[test]
fn the_oldest_supported_version_is_the_one_of_the_recordings() {
	assert_eq!(OLDEST_SUPPORTED_VERSION.to_string(), "2.1.332");
}

#[test]
fn a_program_that_did_not_run_or_printed_no_version_gives_no_version_and_no_hint() {
	for output in [None, Some(""), Some("not a version"), Some("2.1 (Claude Code)")] {
		let detection = detect(output);

		assert_eq!(detection.version, None, "{output:?}");
		assert_eq!(detection.update_hint, None, "{output:?}");
	}
}
