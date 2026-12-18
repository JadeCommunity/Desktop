use jade_client::Client;
use jade_protocol::method::ProjectAdd;
use jade_protocol::method::ProjectAddParameters;
use jade_protocol::method::SessionCreate;
use jade_protocol::method::SessionCreateParameters;
use jade_protocol::method::SessionOpen;
use jade_protocol::method::SessionParameters;
use rune::AppHandle;

use super::refusal::refusal;
use crate::shell::Intent;
use crate::shell::Reply;
use crate::shell::ShellState;

/// Sends the request of `intent` to the host, and gives the shell its reply.
pub async fn answer(client: Client, shell: AppHandle<ShellState>, intent: Intent) {
	let reply = match intent {
		Intent::Open(session) => {
			let result = client
				.request::<SessionOpen>(&SessionParameters { session: session.clone() })
				.await;

			Reply::Opened { session, result: result.map_err(refusal) }
		}
		Intent::Create { project, agent } => {
			let result = client
				.request::<SessionCreate>(&SessionCreateParameters { project, agent })
				.await;

			Reply::Created(result.map_err(refusal))
		}
		Intent::AddProject { folder } => {
			let result = client.request::<ProjectAdd>(&ProjectAddParameters { folder, name: None }).await;

			Reply::ProjectAdded(result.map_err(refusal))
		}
	};

	shell.update(move |state, _| state.receive(reply));
}
