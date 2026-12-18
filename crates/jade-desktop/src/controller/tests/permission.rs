//! Permission requests and questions through a host: the scenarios "Answer" and "Question".

use jade_protocol::ChoiceAnswer;
use jade_protocol::PermissionOptionIdentifier;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::QuestionAnswer;
use jade_protocol::QuestionOptionIdentifier;
use tempfile::TempDir;

use super::support::Answered;
use super::support::Host;
use super::support::Window;
use super::support::connected;
use crate::host::CLIENT_NAME;
use crate::host::tests::support::TestResult;
use crate::shell::Answer;
use crate::shell::fixtures;

/// The recorded permission request of Claude Code.
const REQUEST: &str = "00000000-0000-4000-8000-000000000023";

const CARD: &str = "permission/00000000-0000-4000-8000-000000000023";
const ALLOW: &str = "permission/00000000-0000-4000-8000-000000000023/allow";

/// The mark of the row of the recorded session, which waits for the person.
const MARK: &str = "session/session-1/waiting";

/// The scenario "Answer": the person allows a request of Claude Code, the host gets it, and the card and the mark of
/// the row go.
#[tokio::test]
async fn controller_answers_a_permission_request_and_the_request_closes() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let waiting = fixtures::permission_request();
	let session = waiting.details.identifier.clone();

	host.add_session(waiting)?;

	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window
		.until("the mark of the session that waits", |runtime| return runtime.find(MARK).is_some())
		.await?;

	window.press("session/session-1");
	window
		.until("the card of the request", |runtime| return runtime.find(CARD).is_some())
		.await?;

	window.press(ALLOW);
	window
		.until("the request closed", |runtime| return runtime.find(CARD).is_none())
		.await?;

	window
		.until("the row without its mark", |runtime| return runtime.find(MARK).is_none())
		.await?;

	let allowed = Answer::Permission {
		request: PermissionRequestIdentifier::new(REQUEST),
		option: PermissionOptionIdentifier::new("allow"),
	};

	assert_eq!(host.answers(), [Answered { session, answer: allowed, by: Some(CLIENT_NAME.to_owned()) }]);

	return Ok(());
}

/// The scenario "Question": Pi asks which of three colours, the person picks the second, and the host gets it.
#[tokio::test]
async fn controller_answers_a_question_with_the_option_picked_and_the_question_closes() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let waiting = fixtures::pi_dialog(0);
	let session = waiting.details.identifier.clone();
	let question = waiting.questions[0].identifier.clone();
	let card = ["question/", question.as_str()].concat();
	let green = [card.as_str(), "/option/1"].concat();

	host.add_session(waiting)?;

	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window
		.until("the mark of the session that waits", |runtime| return runtime.find(MARK).is_some())
		.await?;

	window.press("session/session-1");
	window
		.until("the card of the question", |runtime| return runtime.find(&card).is_some())
		.await?;

	window.press(&green);
	window
		.until("the question closed", |runtime| return runtime.find(&card).is_none())
		.await?;

	let picked = QuestionAnswer::Choice(ChoiceAnswer { options: vec![QuestionOptionIdentifier::new("1")] });

	assert_eq!(
		host.answers(),
		[Answered { session, answer: Answer::Question { question, answer: picked }, by: Some(CLIENT_NAME.to_owned()) }]
	);

	return Ok(());
}
