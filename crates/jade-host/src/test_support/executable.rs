use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

/// Writes a shell script named `name` into `folder`, makes it executable and
/// returns its path.
///
/// Linux refuses to run a file while a write descriptor for it is open. A thread
/// that forks at the same moment as this write hands its child a copy of that
/// descriptor, and the child keeps the copy until it calls `exec`. The thread
/// that runs the script then fails with `ExecutableFileBusy`. Nothing here can
/// stop the fork, so a caller that runs the script wraps the run in
/// [`retry_while_busy`](super::retry_while_busy) and waits for the child to exec.
pub fn executable(folder: &Path, name: &str, body: &str) -> io::Result<PathBuf> {
	let path = folder.join(name);

	fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
	fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;

	return Ok(path);
}
