use rune::IconSource;

/// The agent that runs a session, as a row shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
	pub name: String,

	/// The mark of the agent, from the `icon.svg` of its plugin (D-0044), not from Reicon. `None` until the plugin gives
	/// one, and then the row shows no mark.
	pub icon: Option<IconSource>,
}
