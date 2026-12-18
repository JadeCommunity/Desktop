use std::collections::BTreeSet;
use std::path::Path;

use rune::Icon;
use rune_kit::glyphs;
use sha2::Digest;
use sha2::Sha256;
use toml::Table;
use toml::Value;

use super::KEPT_GLYPHS;
use super::SWAPPED_GLYPHS;
use super::generated;
use super::swap::equivalent;

const LIST: &str = include_str!("../../icons.toml");
const GENERATED: &str = include_str!("generated.rs");

/// The glyphs of rune-kit at the revision of Rune that Cargo.toml pins (D-0024). Move it with the revision.
const GLYPH_COUNT: usize = 42;

const TASK_COMMAND: &str = "devenv tasks run desktop:icons";

fn list() -> Table {
	return LIST.parse().expect("icons.toml is TOML");
}

fn listed_icons(list: &Table) -> Vec<String> {
	return list["icons"]
		.as_array()
		.expect("icons is an array")
		.iter()
		.map(|name| return name.as_str().expect("an icon is a string").to_owned())
		.collect();
}

fn sets(list: &Table) -> Vec<(String, String)> {
	return list["sets"]
		.as_table()
		.expect("sets is a table")
		.iter()
		.map(|(name, set)| return (name.clone(), set["version"].as_str().expect("a set has a version").to_owned()))
		.collect();
}

/// The names of the statics that the module declares, in order.
fn declared_names(generated: &str) -> Vec<&str> {
	return generated
		.lines()
		.filter_map(|line| return line.strip_prefix("\tname: \""))
		.filter_map(|line| return line.strip_suffix("\","))
		.collect();
}

/// Compares the generated module with the list: the sets and their versions, the names of the icons, and the digest
/// of the icons. The error names the task that writes the files again.
fn compare_module(list: &Table, generated: &str) -> Result<(), String> {
	let (header, content) = generated.split_once("\n\n").ok_or("the module has no header")?;
	let rerun = format!("Run `{TASK_COMMAND}` and commit the files.");

	let digest = format!("{:x}", Sha256::digest(content.as_bytes()));

	if !header.ends_with(&format!("sha256:{digest}")) {
		return Err(format!("the icons of generated.rs differ from the digest in its header. {rerun}"));
	}

	let sets = sets(list);
	let set_lines: Vec<&str> = header.lines().filter(|line| return line.starts_with("//! - ")).collect();

	if set_lines.len() != sets.len() {
		return Err(format!(
			"the header of generated.rs names {} sets and icons.toml pins {}. {rerun}",
			set_lines.len(),
			sets.len()
		));
	}

	for (name, version) in &sets {
		let pinned = format!("`@iconify-json/{name}` {version},");

		if !set_lines.iter().any(|line| return line.contains(&pinned)) {
			return Err(format!("the header of generated.rs does not name {pinned}. {rerun}"));
		}
	}

	let declared = declared_names(content);

	if declared != listed_icons(list) {
		return Err(format!(
			"generated.rs declares {declared:?}, and icons.toml lists {:?}. {rerun}",
			listed_icons(list)
		));
	}

	return Ok(());
}

/// Checks that the `icon.svg` of an agent draws the icon that the module holds, in the color of the list, and names
/// its source and its trademark.
fn compare_document(document: &str, icon: &Icon, color: &str) -> Result<(), String> {
	let drawing = icon.body.replace("fill=\"currentColor\"", &format!("fill=\"{color}\""));
	let rerun = format!("Run `{TASK_COMMAND}` and commit the files.");

	if !document.contains(&drawing) {
		return Err(format!("the document does not draw {} in {color}. {rerun}", icon.name));
	}

	for required in [icon.name, "trademark", "<!--"] {
		if !document.contains(required) {
			return Err(format!("the document does not hold {required:?}. {rerun}"));
		}
	}

	return Ok(());
}

fn workspace_file(path: &str) -> String {
	let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path);

	return std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("could not read {}: {error}", file.display()));
}

#[test]
fn the_generated_module_follows_the_list() {
	if let Err(message) = compare_module(&list(), GENERATED) {
		panic!("{message}");
	}
}

#[test]
fn a_module_that_changed_alone_fails_and_names_the_task() {
	let changed = GENERATED.replacen("<path", "<g><path", 1);

	let message = compare_module(&list(), &changed).expect_err("an icon changed");

	assert!(message.contains(TASK_COMMAND), "{message}");
}

#[test]
fn a_list_that_changed_alone_fails_and_names_the_task() {
	let added = LIST.replacen("icons = [", "icons = [\n\t\"reicon:bell\",", 1);
	let repinned = LIST.replacen("version = \"1.2.7\"", "version = \"1.2.8\"", 1);

	for changed in [added, repinned] {
		let list: Table = changed.parse().expect("the changed list is TOML");
		let message = compare_module(&list, GENERATED).expect_err("the list changed");

		assert!(message.contains(TASK_COMMAND), "{message}");
	}
}

#[test]
fn the_header_names_every_set_its_version_and_its_license() {
	let header = GENERATED.split_once("\n\n").expect("the module has a header").0;

	for (name, version) in sets(&list()) {
		let line = header
			.lines()
			.find(|line| return line.contains(&format!("`@iconify-json/{name}`")))
			.unwrap_or_else(|| panic!("the header does not name {name}"));

		assert!(line.contains(&format!("`@iconify-json/{name}` {version},")), "{line}");
		assert!(line.contains(", license "), "{line}");
	}
}

#[test]
fn every_listed_icon_is_in_the_index_once() {
	let indexed: Vec<&str> = generated::ALL.iter().map(|icon| return icon.name).collect();

	assert_eq!(indexed, declared_names(GENERATED));
	assert_eq!(indexed.iter().collect::<BTreeSet<_>>().len(), indexed.len());
}

#[test]
fn the_icon_of_each_agent_plugin_draws_the_listed_mark() {
	let list = list();
	let agents = list["agents"].as_array().expect("agents is an array");

	assert_ne!(agents.len(), 0);

	for agent in agents {
		let field = |name: &str| {
			return agent[name]
				.as_str()
				.unwrap_or_else(|| panic!("an agent has a {name}"))
				.to_owned();
		};

		let icon = generated::ALL
			.iter()
			.find(|icon| return icon.name == field("icon"))
			.unwrap_or_else(|| panic!("{} is not generated", field("icon")));

		if let Err(message) = compare_document(&workspace_file(&field("document")), icon, &field("color")) {
			panic!("{}: {message}", field("document"));
		}
	}
}

#[test]
fn an_icon_document_that_changed_alone_fails_and_names_the_task() {
	let list = list();
	let agent = &list["agents"][0];
	let document = workspace_file(agent["document"].as_str().expect("an agent has a document"));
	let icon = generated::ALL
		.iter()
		.find(|icon| return Value::String(icon.name.to_owned()) == agent["icon"])
		.expect("the agent's icon is generated");

	let drawn_in_another_color = document.replace("#D97757", "#000000");
	let message = compare_document(&drawn_in_another_color, icon, "#D97757").expect_err("the color changed");

	assert!(message.contains(TASK_COMMAND), "{message}");
}

#[test]
fn every_glyph_of_rune_kit_is_swapped_or_kept_once() {
	let names: Vec<&str> = SWAPPED_GLYPHS
		.iter()
		.map(|(glyph, _)| return glyph.name)
		.chain(KEPT_GLYPHS.iter().map(|(glyph, _)| return glyph.name))
		.collect();

	assert_eq!(names.len(), GLYPH_COUNT, "{names:?}");
	assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), GLYPH_COUNT, "a glyph is listed twice: {names:?}");

	for (glyph, reason) in KEPT_GLYPHS {
		assert!(!reason.is_empty(), "{} is kept with no reason", glyph.name);
	}
}

#[test]
fn every_glyph_has_the_name_that_rune_kit_gives_its_glyphs() {
	let names = SWAPPED_GLYPHS
		.iter()
		.map(|(glyph, _)| return glyph.name)
		.chain(KEPT_GLYPHS.iter().map(|(glyph, _)| return glyph.name));

	for name in names {
		assert!(name.starts_with("kit-"), "{name} is not a glyph of rune-kit");
	}

	assert_eq!(glyphs::CHECK.name, "kit-check");
}

#[test]
fn every_equivalent_is_a_listed_reicon_icon() {
	for (glyph, reicon) in SWAPPED_GLYPHS {
		assert!(reicon.name.starts_with("reicon:"), "{} draws as {}", glyph.name, reicon.name);
		assert!(
			generated::ALL.iter().any(|listed| return std::ptr::eq(*listed, *reicon)),
			"{} is not listed",
			reicon.name
		);
	}
}

#[test]
fn the_swap_draws_reicon_in_place_of_a_glyph_and_nothing_else() {
	assert_eq!(equivalent(&glyphs::SEARCH).map(|icon| return icon.name), Some("reicon:search"));
	assert_eq!(equivalent(&glyphs::CLOSE).map(|icon| return icon.name), Some("reicon:x"));

	assert!(equivalent(&glyphs::RESIZE_GRIP).is_none());
	assert!(equivalent(&generated::REICON_SEARCH).is_none());
}

#[test]
fn what_is_on_draws_the_filled_weight() {
	assert_eq!(equivalent(&glyphs::STAR).map(|icon| return icon.name), Some("reicon:star"));
	assert_eq!(equivalent(&glyphs::STAR_FILLED).map(|icon| return icon.name), Some("reicon:star-filled"));
}
