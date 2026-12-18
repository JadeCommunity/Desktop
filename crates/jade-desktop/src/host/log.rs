use std::fs::DirBuilder;
use std::fs::File;
use std::fs::OpenOptions;
use std::io;
use std::io::Read;
use std::io::Seek;
use std::io::SeekFrom;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Stdio;

/// The name of the file that holds what a host that the application started writes.
pub const LOG_FILE_NAME: &str = "host.log";

/// The folder of the logs in the state directory, where `jade-host` keeps its own logs.
const LOGS_DIRECTORY: &str = "logs";

/// The mode that the host gives the state directory, because the logs and the socket are private to the person.
const DIRECTORY_MODE: u32 = 0o700;

const FILE_MODE: u32 = 0o600;

/// How many of the last lines of a failed host the shell shows.
const SHOWN_LINES: usize = 20;

/// The path of the log file of the host whose state directory is `state_directory`.
#[must_use]
pub fn log_path(state_directory: &Path) -> PathBuf {
	return state_directory.join(LOGS_DIRECTORY).join(LOG_FILE_NAME);
}

/// The log file of one host that the application starts. The host's standard output and error go into it.
#[derive(Debug)]
pub struct HostLog {
	path: PathBuf,
	file: File,

	/// Where the file ended before the host began, so that a failure shows only what this host wrote.
	offset: u64,
}

impl HostLog {
	/// Opens the log file for appending, and creates the state directory and its logs folder when they are
	/// missing.
	///
	/// # Errors
	///
	/// Returns the error of the operation that failed.
	pub fn open(state_directory: &Path) -> io::Result<Self> {
		let path = log_path(state_directory);

		if let Some(folder) = path.parent() {
			DirBuilder::new().recursive(true).mode(DIRECTORY_MODE).create(folder)?;
		}

		let file = OpenOptions::new().create(true).append(true).mode(FILE_MODE).open(&path)?;
		let offset = file.metadata()?.len();

		return Ok(Self { path, file, offset });
	}

	#[must_use]
	pub fn path(&self) -> &Path {
		return &self.path;
	}

	/// Two handles of the file, for the standard output and the standard error of the host.
	///
	/// # Errors
	///
	/// Returns the error of duplicating the file handle.
	pub fn outputs(&self) -> io::Result<(Stdio, Stdio)> {
		return Ok((Stdio::from(self.file.try_clone()?), Stdio::from(self.file.try_clone()?)));
	}

	/// The last lines that the host wrote since this log was opened. Empty when it wrote nothing, or when the
	/// file cannot be read.
	#[must_use]
	pub fn written(&self) -> String {
		let mut bytes = Vec::new();

		let read = File::open(&self.path).and_then(|mut file| {
			file.seek(SeekFrom::Start(self.offset))
				.and_then(|_| file.read_to_end(&mut bytes))
		});

		if read.is_err() {
			return String::new();
		}

		let text = String::from_utf8_lossy(&bytes);
		let lines: Vec<&str> = text.lines().map(str::trim_end).filter(|line| !line.is_empty()).collect();
		let first = lines.len().saturating_sub(SHOWN_LINES);

		return lines[first..].join("\n");
	}
}
