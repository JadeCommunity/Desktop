use super::BACKUP_COUNT;
use super::CURRENT_VERSION;
use super::DIRECTORY_MODE;
use super::HostLock;
use super::Migration;
use super::RotatingLog;
use super::StateDirectory;
use super::StateError;
use std::error::Error;
use std::fs;
use std::io;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

type TestResult = Result<(), Box<dyn Error>>;

fn append_marker(directory: &Path, marker: &str) -> io::Result<()> {
	for path in [directory.join("host.sqlite"), directory.join("profiles/Default/profile.sqlite")] {
		let mut content = fs::read_to_string(&path).unwrap_or_default();
		content.push_str(marker);
		fs::write(path, content)?;
	}

	return Ok(());
}

fn migrate_one(directory: &Path) -> io::Result<()> {
	return append_marker(directory, "1->2;");
}

fn migrate_two(directory: &Path) -> io::Result<()> {
	return append_marker(directory, "2->3;");
}

// The signature is the one of `Migration::apply`.
#[allow(clippy::unnecessary_wraps)]
fn do_nothing(_: &Path) -> io::Result<()> {
	return Ok(());
}

fn fail(_: &Path) -> io::Result<()> {
	return Err(io::Error::other("broken"));
}

const MIGRATIONS: &[Migration] =
	&[Migration { from: 1, apply: migrate_one }, Migration { from: 2, apply: migrate_two }];

#[test]
fn creates_the_directory_when_missing() -> TestResult {
	let root = tempfile::tempdir()?;
	let path = root.path().join("state");

	let state = StateDirectory::open(&path)?;

	assert_eq!(state.version()?, CURRENT_VERSION);
	assert_eq!(fs::read_to_string(path.join("version"))?, "1\n");
	assert!(path.join("logs").is_dir());
	assert!(path.join("profiles/Default").is_dir());
	assert_eq!(state.backups()?.len(), 0);

	return Ok(());
}

fn mode_of(path: &Path) -> io::Result<u32> {
	return Ok(fs::metadata(path)?.permissions().mode() & 0o777);
}

#[test]
fn a_new_directory_is_private_to_the_user() -> TestResult {
	let root = tempfile::tempdir()?;
	let path = root.path().join("state");

	StateDirectory::open(&path)?;

	assert_eq!(mode_of(&path)?, 0o700);

	return Ok(());
}

#[test]
fn a_directory_with_a_wider_mode_is_tightened() -> TestResult {
	let root = tempfile::tempdir()?;
	let path = root.path().join("state");
	StateDirectory::open(&path)?;
	fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;

	StateDirectory::open(&path)?;

	assert_eq!(mode_of(&path)?, 0o700);

	return Ok(());
}

#[test]
fn an_existing_empty_directory_with_a_wider_mode_is_tightened() -> TestResult {
	let root = tempfile::tempdir()?;
	let path = root.path().join("state");
	fs::create_dir(&path)?;
	fs::set_permissions(&path, fs::Permissions::from_mode(0o777))?;

	StateDirectory::open(&path)?;

	assert_eq!(mode_of(&path)?, 0o700);

	return Ok(());
}

#[test]
fn opening_twice_changes_nothing() -> TestResult {
	let root = tempfile::tempdir()?;

	StateDirectory::open(root.path())?;
	let state = StateDirectory::open(root.path())?;

	assert_eq!(state.version()?, CURRENT_VERSION);
	assert_eq!(state.backups()?.len(), 0);

	return Ok(());
}

#[test]
fn migrates_an_older_directory_and_copies_the_databases() -> TestResult {
	let root = tempfile::tempdir()?;
	StateDirectory::open_with(root.path(), 1, &[])?;
	fs::write(root.path().join("host.sqlite"), "host;")?;
	fs::write(root.path().join("profiles/Default/profile.sqlite"), "profile;")?;

	let state = StateDirectory::open_with(root.path(), 3, MIGRATIONS)?;

	assert_eq!(state.version()?, 3);
	assert_eq!(fs::read_to_string(root.path().join("host.sqlite"))?, "host;1->2;2->3;");

	let backups = state.backups()?;

	assert_eq!(backups.len(), 1);
	assert_eq!(fs::read_to_string(backups[0].join("host.sqlite"))?, "host;");
	assert_eq!(fs::read_to_string(backups[0].join("profiles/Default/profile.sqlite"))?, "profile;");
	assert_eq!(fs::read_to_string(backups[0].join("version"))?, "1\n");

	return Ok(());
}

#[test]
fn keeps_at_most_three_copies() -> TestResult {
	let root = tempfile::tempdir()?;
	let migrations: Vec<Migration> = (1..=6).map(|from| Migration { from, apply: do_nothing }).collect();
	StateDirectory::open_with(root.path(), 1, &[])?;

	for version in 2..=7 {
		StateDirectory::open_with(root.path(), version, &migrations)?;
	}

	let backups = StateDirectory::open_with(root.path(), 7, &migrations)?.backups()?;

	assert_eq!(backups.len(), BACKUP_COUNT);
	assert!(backups[0].ends_with("000004-version-4"), "{backups:?}");
	assert!(backups[2].ends_with("000006-version-6"), "{backups:?}");

	return Ok(());
}

#[test]
fn refuses_a_newer_directory_and_changes_nothing() -> TestResult {
	let root = tempfile::tempdir()?;
	fs::write(root.path().join("version"), "9\n")?;

	let error = StateDirectory::open(root.path()).unwrap_err();

	assert!(matches!(error, StateError::NewerDirectory { found: 9, supported: 1, .. }));

	let message = error.to_string();

	assert!(message.contains('9') && message.contains('1'), "{message}");
	assert_eq!(fs::read_dir(root.path())?.count(), 1);
	assert_eq!(fs::read_to_string(root.path().join("version"))?, "9\n");

	return Ok(());
}

#[test]
fn failed_migration_keeps_the_old_version_and_the_copy() -> TestResult {
	let root = tempfile::tempdir()?;
	StateDirectory::open_with(root.path(), 1, &[])?;
	fs::write(root.path().join("host.sqlite"), "host;")?;

	let error = StateDirectory::open_with(root.path(), 2, &[Migration { from: 1, apply: fail }]).unwrap_err();

	assert!(matches!(error, StateError::Migration { from: 1, .. }));
	assert_eq!(fs::read_to_string(root.path().join("version"))?, "1\n");

	let state = StateDirectory::open_with(root.path(), 1, &[])?;

	assert_eq!(state.backups()?.len(), 1);

	return Ok(());
}

#[test]
fn missing_migration_is_an_error() -> TestResult {
	let root = tempfile::tempdir()?;
	StateDirectory::open_with(root.path(), 1, &[])?;

	let error = StateDirectory::open_with(root.path(), 2, &[]).unwrap_err();

	assert!(matches!(error, StateError::MissingMigration { from: 1 }));

	return Ok(());
}

#[test]
fn rejects_an_invalid_version_file() -> TestResult {
	let root = tempfile::tempdir()?;
	fs::write(root.path().join("version"), "abc")?;

	let error = StateDirectory::open(root.path()).unwrap_err();

	assert!(matches!(error, StateError::InvalidVersion { .. }));

	return Ok(());
}

#[test]
fn log_rotates_at_the_size_limit_and_drops_the_oldest() -> TestResult {
	let root = tempfile::tempdir()?;
	let mut log = RotatingLog::open(root.path().join("jade.log"), 10, 2)?;

	for line in ["aaaaaaaa\n", "bbbbbbbb\n", "cccccccc\n", "dddddddd\n"] {
		log.write_all(line.as_bytes())?;
	}

	log.flush()?;

	let read = |name: &str| fs::read_to_string(root.path().join(name));

	assert_eq!(read("jade.log")?, "dddddddd\n");
	assert_eq!(read("jade.log.1")?, "cccccccc\n");
	assert_eq!(read("jade.log.2")?, "bbbbbbbb\n");
	assert!(!root.path().join("jade.log.3").exists());

	return Ok(());
}

#[test]
fn log_continues_a_file_from_an_earlier_run() -> TestResult {
	let root = tempfile::tempdir()?;
	let path = root.path().join("jade.log");
	fs::write(&path, "123456789")?;

	let mut log = RotatingLog::open(&path, 10, 1)?;
	log.write_all(b"abc\n")?;

	assert_eq!(fs::read_to_string(root.path().join("jade.log.1"))?, "123456789");
	assert_eq!(fs::read_to_string(&path)?, "abc\n");

	return Ok(());
}

#[test]
fn lock_is_reported_as_held_only_while_a_host_has_it() -> TestResult {
	let root = tempfile::tempdir()?;
	let directory = root.path().join("state");

	assert!(!HostLock::is_held(&directory)?, "a missing directory has no host");

	let lock = HostLock::acquire(&directory)?;

	assert!(HostLock::is_held(&directory)?);

	drop(lock);

	assert!(!HostLock::is_held(&directory)?, "a lock file without a lock has no host");

	return Ok(());
}

#[test]
fn lock_is_held_by_one_host_at_a_time() -> TestResult {
	let root = tempfile::tempdir()?;
	let directory = root.path().join("state");

	let first = HostLock::acquire(&directory)?;

	assert!(matches!(HostLock::acquire(&directory), Err(StateError::HostRunning { .. })));

	drop(first);

	HostLock::acquire(&directory)?;

	return Ok(());
}

#[test]
fn lock_creates_a_private_directory() -> TestResult {
	let root = tempfile::tempdir()?;
	let directory = root.path().join("state");

	let _lock = HostLock::acquire(&directory)?;

	assert_eq!(fs::metadata(&directory)?.permissions().mode() & 0o777, DIRECTORY_MODE);

	return Ok(());
}

#[test]
fn directory_opens_while_the_lock_is_held() -> TestResult {
	let root = tempfile::tempdir()?;
	let directory = root.path().join("state");

	let _lock = HostLock::acquire(&directory)?;

	assert_eq!(StateDirectory::open(&directory)?.version()?, CURRENT_VERSION);

	return Ok(());
}

#[test]
fn log_rejects_zero_limits() -> TestResult {
	let root = tempfile::tempdir()?;

	assert!(RotatingLog::open(root.path().join("a.log"), 0, 1).is_err());
	assert!(RotatingLog::open(root.path().join("b.log"), 1, 0).is_err());

	return Ok(());
}
