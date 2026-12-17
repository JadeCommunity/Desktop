use crate::location::SOCKET_FILE_NAME;
use crate::location::socket_path_in;
use crate::location::xdg_directory;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn default_paths_follow_xdg() {
	let os = |text: &str| Some(OsString::from(text));

	assert_eq!(xdg_directory(os("/xdg"), os("/home/a"), ".config"), Some(PathBuf::from("/xdg/jade")));
	assert_eq!(xdg_directory(None, os("/home/a"), ".local/state"), Some(PathBuf::from("/home/a/.local/state/jade")));
	assert_eq!(xdg_directory(os("relative"), os("/home/a"), ".config"), Some(PathBuf::from("/home/a/.config/jade")));
	assert_eq!(xdg_directory(os(""), os("/home/a"), ".config"), Some(PathBuf::from("/home/a/.config/jade")));
	assert_eq!(xdg_directory(None, None, ".config"), None);
}

#[test]
fn the_socket_is_a_file_of_the_state_directory() {
	assert_eq!(SOCKET_FILE_NAME, "host.sock");
	assert_eq!(socket_path_in(Path::new("/state/jade")), PathBuf::from("/state/jade/host.sock"));
}
