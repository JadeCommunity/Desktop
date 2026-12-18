//! What `claude --version` says about the installed Claude Code.

use semver::Version;

/// The oldest version of Claude Code that this plugin supports. It is the
/// version that the recordings of the plugin were made with (D-0080). Lower it
/// only with a recording of an older version.
pub const OLDEST_SUPPORTED_VERSION: Version = Version::new(2, 1, 332);

/// What the plugin found out about the installed Claude Code.
#[derive(Debug, PartialEq, Eq)]
pub struct Detection {
	/// The version, or nothing when the output of `claude --version` has none.
	pub version: Option<String>,

	/// The hint for the person when the plugin does not support the version.
	pub update_hint: Option<String>,
}

/// Reads the output of `claude --version`, which looks like
/// `2.1.332 (Claude Code)`. Nothing stands for a program that did not run or
/// that printed no version.
pub fn detect(output: Option<&str>) -> Detection {
	let version = output
		.and_then(|text| return text.split_whitespace().next())
		.and_then(|word| return Version::parse(word).ok());

	let update_hint = version
		.as_ref()
		.filter(|version| return **version < OLDEST_SUPPORTED_VERSION)
		.map(|version| {
			return format!(
				"Claude Code {version} is older than {OLDEST_SUPPORTED_VERSION}, the oldest version that this plugin supports. Update it with `claude update`."
			);
		});

	return Detection { version: version.map(|version| return version.to_string()), update_hint };
}
