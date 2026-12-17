use super::Configuration;
use super::ConfigurationError;
use super::paths::resolve;
use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

type TestResult = Result<(), Box<dyn Error>>;

fn environment(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
	return pairs
		.iter()
		.map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
		.collect();
}

fn agent(identifier: &str, program: &str) -> String {
	return format!("[[agents]]\nidentifier = \"{identifier}\"\nname = \"A\"\nprogram = \"{program}\"\n");
}

#[test]
fn empty_file_gives_the_defaults() -> TestResult {
	assert_eq!(Configuration::parse("")?, Configuration::default());

	return Ok(());
}

#[test]
fn missing_explicit_file_is_an_error() -> TestResult {
	let directory = tempfile::tempdir()?;
	let error = Configuration::load(Some(&directory.path().join("config.toml"))).unwrap_err();

	assert!(matches!(error, ConfigurationError::Read { .. }));

	return Ok(());
}

#[test]
fn loads_a_file_from_a_path() -> TestResult {
	let directory = tempfile::tempdir()?;
	let path = directory.path().join("config.toml");
	fs::write(&path, "[environment]\nadd = { A = \"1\" }\n")?;

	let configuration = Configuration::load(Some(&path))?;

	assert_eq!(configuration.environment.add, environment(&[("A", "1")]));

	return Ok(());
}

#[test]
fn parses_environment_changes_and_agents() -> TestResult {
	let configuration = Configuration::parse(
		r#"
[environment]
add = { EDITOR = "hx" }
replace = { PATH = "/bin" }
remove = ["SECRET"]

[[agents]]
identifier = "mine"
name = "Mine"
program = "mine-agent"
arguments = ["--acp"]
environment = { LEVEL = "3" }
configuration_variable = "MINE_HOME"
icon = "mine.svg"
install_hint = "npm install -g mine-agent"

[[agents]]
identifier = "bare"
name = "Bare"
program = "/usr/bin/bare"
"#,
	)?;

	assert_eq!(configuration.environment.remove, ["SECRET"]);
	assert_eq!(configuration.agents.len(), 2);

	let agent = &configuration.agents[0];

	assert_eq!(agent.identifier, "mine");
	assert_eq!(agent.arguments, ["--acp"]);
	assert_eq!(agent.configuration_variable.as_deref(), Some("MINE_HOME"));
	assert_eq!(agent.install_hint.as_deref(), Some("npm install -g mine-agent"));
	assert_eq!(configuration.agents[1].arguments.len(), 0);

	return Ok(());
}

#[test]
fn environment_changes_apply_in_order() -> TestResult {
	let configuration = Configuration::parse(
		r#"
[environment]
add = { KEPT = "new", FRESH = "new" }
replace = { REPLACED = "new" }
remove = ["GONE"]
"#,
	)?;

	let mut captured = environment(&[("KEPT", "old"), ("REPLACED", "old"), ("GONE", "old")]);

	configuration.environment.apply(&mut captured);

	assert_eq!(captured, environment(&[("KEPT", "old"), ("FRESH", "new"), ("REPLACED", "new")]));

	return Ok(());
}

#[test]
fn unknown_key_names_the_key() {
	let error = Configuration::parse("colour = \"red\"\n").unwrap_err();

	assert!(error.to_string().contains("colour"), "{error}");
}

#[test]
fn unknown_agent_key_names_the_key() {
	let error = Configuration::parse(&format!("{}speed = 1\n", agent("a", "a"))).unwrap_err();

	assert!(error.to_string().contains("speed"), "{error}");
}

#[test]
fn wrong_type_names_the_key() {
	let error = Configuration::parse("[environment]\nremove = \"SECRET\"\n").unwrap_err();

	assert!(error.to_string().contains("remove"), "{error}");
}

#[test]
fn error_names_the_file() -> TestResult {
	let directory = tempfile::tempdir()?;
	let path = directory.path().join("config.toml");
	fs::write(&path, "colour = 1\n")?;

	let error = Configuration::load(Some(&path)).unwrap_err();

	assert!(error.to_string().contains("config.toml"), "{error}");

	return Ok(());
}

#[test]
fn rejects_an_empty_program() {
	let error = Configuration::parse(&agent("a", "")).unwrap_err();

	assert!(error.to_string().contains("agents[0].program"), "{error}");
}

#[test]
fn rejects_duplicate_agent_identifiers() {
	let error = Configuration::parse(&format!("{}{}", agent("a", "a"), agent("a", "b"))).unwrap_err();

	assert!(error.to_string().contains("agents[1].identifier"), "{error}");
}

#[test]
fn rejects_a_variable_name_with_an_equals_sign() {
	let error = Configuration::parse("[environment]\nadd = { \"A=B\" = \"1\" }\n").unwrap_err();

	assert!(error.to_string().contains("environment.add"), "{error}");
}

#[test]
fn default_paths_follow_xdg() {
	let os = |text: &str| Some(OsString::from(text));

	assert_eq!(resolve(os("/xdg"), os("/home/a"), ".config"), Some(PathBuf::from("/xdg/jade")));
	assert_eq!(resolve(None, os("/home/a"), ".local/state"), Some(PathBuf::from("/home/a/.local/state/jade")));
	assert_eq!(resolve(os("relative"), os("/home/a"), ".config"), Some(PathBuf::from("/home/a/.config/jade")));
	assert_eq!(resolve(None, None, ".config"), None);
}
