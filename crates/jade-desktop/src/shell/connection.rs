use std::path::PathBuf;

use jade_protocol::VersionRange;

/// How the application stands with the local host. `crate::host` fills it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ConnectionState {
	/// The first attempt to reach a host runs, or the host that the application started is still starting.
	#[default]
	Connecting,

	Connected,

	/// The application was connected, and no host answers now. It tries again by itself.
	Reconnecting,

	/// The host speaks no protocol version that the application does. The ranges tell the person which side to update.
	VersionNotSupported {
		application: VersionRange,
		host: VersionRange,
	},

	/// The host that the application started ended before it served.
	HostDidNotStart {
		/// What the host said, or how it ended.
		reason: String,

		/// The file that holds what the host wrote. `None` when the application has no state directory to put it in.
		log_file: Option<PathBuf>,
	},
}
