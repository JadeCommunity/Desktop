use jade_protocol::Question;
use jade_protocol::StopReason;
use jade_protocol::Update;

/// What the driver asks the host to do.
///
/// It has the cases of `driver.action` in `wit/host.wit` that Pi needs, with
/// typed values where the interface has JSON. Pi has no permission requests,
/// so there is no case for one.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
	/// Publish an update of the session.
	Emit(Box<Update>),

	/// Write the bytes to Pi's standard input.
	Write(Vec<u8>),

	/// Ask the person a question. Only the person answers it.
	AskQuestion(Box<Question>),

	/// End the turn, with the reason Pi gave, if any.
	EndTurn(Option<StopReason>),

	/// Pi needs the person to sign in. The text is the hint for the person.
	/// The host ends the turn and the process.
	SignInRequired(String),

	/// Stop Pi's process.
	Stop,
}

impl Action {
	/// Publishes `update`.
	#[must_use]
	pub fn emit(update: Update) -> Self {
		return Self::Emit(Box::new(update));
	}
}
