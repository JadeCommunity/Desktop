use std::fs;
use std::fs::File;
use std::fs::OpenOptions;
use std::io;
use std::io::Write;
use std::path::PathBuf;

/// A log file that rotates by size.
///
/// The current file is `<name>`. When a write would pass `maximum_bytes`,
/// the file becomes `<name>.1`, the older ones move up by one, and the file
/// `<name>.<maximum_files>` is removed.
#[derive(Debug)]
pub struct RotatingLog {
	path: PathBuf,
	file: File,
	size: u64,
	maximum_bytes: u64,
	maximum_files: usize,
}

impl RotatingLog {
	/// Opens `path` for appending.
	///
	/// `maximum_files` is the count of rotated files kept next to the current
	/// one.
	///
	/// # Errors
	///
	/// Returns an error when the file cannot be opened, or with
	/// [`io::ErrorKind::InvalidInput`] when a limit is zero.
	pub fn open(path: impl Into<PathBuf>, maximum_bytes: u64, maximum_files: usize) -> io::Result<Self> {
		if maximum_bytes == 0 || maximum_files == 0 {
			return Err(io::Error::new(io::ErrorKind::InvalidInput, "the log limits must be greater than zero"));
		}

		let path = path.into();
		let file = OpenOptions::new().create(true).append(true).open(&path)?;
		let size = file.metadata()?.len();

		return Ok(Self { path, file, size, maximum_bytes, maximum_files });
	}

	fn rotated(&self, index: usize) -> PathBuf {
		let mut name = self.path.clone().into_os_string();
		name.push(format!(".{index}"));

		return PathBuf::from(name);
	}

	fn rotate(&mut self) -> io::Result<()> {
		self.file.flush()?;

		ignore_missing(fs::remove_file(self.rotated(self.maximum_files)))?;

		for index in (1..self.maximum_files).rev() {
			ignore_missing(fs::rename(self.rotated(index), self.rotated(index + 1)))?;
		}

		fs::rename(&self.path, self.rotated(1))?;
		self.file = OpenOptions::new().create(true).append(true).open(&self.path)?;
		self.size = 0;

		return Ok(());
	}
}

impl Write for RotatingLog {
	fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
		let length = buffer.len() as u64;

		if self.size > 0 && self.size + length > self.maximum_bytes {
			self.rotate()?;
		}

		let written = self.file.write(buffer)?;
		self.size += written as u64;

		return Ok(written);
	}

	fn flush(&mut self) -> io::Result<()> {
		return self.file.flush();
	}
}

fn ignore_missing(result: io::Result<()>) -> io::Result<()> {
	return match result {
		Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
		_ => Ok(()),
	};
}
