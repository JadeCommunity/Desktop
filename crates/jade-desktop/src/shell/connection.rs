/// Whether the shell can reach a host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConnectionState {
	#[default]
	Connected,

	/// No host answers.
	HostNotReachable,
}
