//! Reading the version of Pi and deciding whether the plugin supports it
//! (D-0080).

use semver::Version;

/// The oldest version of Pi that the plugin supports. It is the version the
/// recordings were made with. It goes lower only with a recording of an older
/// version.
pub const OLDEST_SUPPORTED_VERSION: Version = Version::new(1, 8, 0);

/// Whether the plugin supports the installed version of Pi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Support {
	/// The plugin supports the version, or could not read it.
	Supported,

	/// The plugin does not support the version. The text is a hint for the
	/// person.
	Unsupported(String),
}

/// What the plugin found out about the installed Pi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
	/// The version that `pi --version` printed, or nothing when it printed none.
	pub version: Option<String>,

	pub support: Support,
}

/// Reads what `pi --version` wrote to its standard output.
///
/// A version that is not a semantic version counts as supported, because the
/// plugin cannot tell that it is too old.
#[must_use]
pub fn detect(standard_output: &str) -> Detection {
	let version = standard_output
		.lines()
		.map(str::trim)
		.find(|line| return !line.is_empty())
		.map(str::to_owned);

	let support = version.as_deref().map_or(Support::Supported, support);

	return Detection { version, support };
}

fn support(version: &str) -> Support {
	let Ok(parsed) = Version::parse(version.trim_start_matches('v')) else {
		return Support::Supported;
	};

	// A pre-release of the oldest version counts as that version.
	let release = Version::new(parsed.major, parsed.minor, parsed.patch);

	if release >= OLDEST_SUPPORTED_VERSION {
		return Support::Supported;
	}

	return Support::Unsupported(format!(
		"Pi {version} is older than {OLDEST_SUPPORTED_VERSION}, the oldest version that this plugin supports. Update Pi."
	));
}

#[cfg(test)]
mod tests {
	use super::Support;
	use super::detect;

	#[test]
	fn detect_reads_the_version_from_the_first_line() {
		let detection = detect("1.8.0\n");

		assert_eq!(detection.version.as_deref(), Some("1.8.0"));
		assert_eq!(detection.support, Support::Supported);
	}

	#[test]
	fn detect_supports_a_newer_version() {
		assert_eq!(detect("2.0.1").support, Support::Supported);
		assert_eq!(detect("1.10.0").support, Support::Supported);
	}

	#[test]
	fn detect_supports_a_prerelease_of_the_oldest_version() {
		assert_eq!(detect("1.8.0-rc.1").support, Support::Supported);
	}

	#[test]
	fn detect_refuses_an_older_version_and_names_the_oldest_supported_one() {
		let Support::Unsupported(hint) = detect("1.7.9\n").support else {
			panic!("1.7.9 is older than the oldest supported version");
		};

		assert!(hint.contains("1.7.9"), "{hint}");
		assert!(hint.contains("1.8.0"), "{hint}");
	}

	#[test]
	fn detect_supports_a_version_that_it_cannot_read() {
		let detection = detect("not a version");

		assert_eq!(detection.version.as_deref(), Some("not a version"));
		assert_eq!(detection.support, Support::Supported);
	}

	#[test]
	fn detect_reports_no_version_for_an_empty_output() {
		let detection = detect("\n");

		assert_eq!(detection.version, None);
		assert_eq!(detection.support, Support::Supported);
	}
}
