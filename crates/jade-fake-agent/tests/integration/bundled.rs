//! The scripts recorded from real agents load, and the fake agent plays them back as recorded.

use crate::support::LIMIT;
use crate::support::fake_agent;
use agent_client_protocol::v1::schema::SessionUpdate;
use jade_fake_agent::client::Conversation;
use jade_fake_agent::client::Event;
use jade_fake_agent::client::Options;
use jade_fake_agent::client::connect;
use jade_fake_agent::script::Script;
use jade_fake_agent::script::Step;
use std::path::Path;
use std::path::PathBuf;

fn bundled_scripts() -> Vec<(PathBuf, Script)> {
	let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts");

	let mut scripts: Vec<(PathBuf, Script)> = std::fs::read_dir(directory)
		.expect("the scripts directory exists")
		.map(|entry| return entry.expect("the entry is readable").path())
		.filter(|path| return path.extension().is_some_and(|extension| return extension == "json"))
		.map(|path| {
			let script = Script::from_path(&path).expect("the recorded script loads");

			return (path, script);
		})
		.collect();

	scripts.sort_by(|left, right| return left.0.cmp(&right.0));

	return scripts;
}

/// The updates a turn sends when the client allows every tool call, and how many permission requests it makes.
fn expected(steps: &[Step]) -> (Vec<SessionUpdate>, usize) {
	let mut updates = Vec::new();
	let mut permissions = 0;

	for step in steps {
		match step {
			Step::Update { update } => updates.push(update.clone()),
			Step::Permission(permission) => {
				permissions += 1;
				let (inner, inner_permissions) = expected(&permission.allowed);
				updates.extend(inner);
				permissions += inner_permissions;
			}
			Step::EndTurn { .. } | Step::Exit { .. } => {}
		}
	}

	return (updates, permissions);
}

#[test]
fn claude_code_and_pi_have_recorded_scripts() {
	let names: Vec<String> = bundled_scripts()
		.into_iter()
		.filter_map(|(_, script)| return script.agent)
		.collect();

	assert_eq!(names, ["claude-code", "pi"]);
}

#[tokio::test]
async fn the_fake_agent_plays_every_recorded_turn_as_recorded() {
	for (path, script) in bundled_scripts() {
		let prompts: Vec<String> = script.turns.iter().map(|turn| return turn.prompt.clone()).collect();
		let conversation = Conversation::run(
			fake_agent(&path),
			Options { timeout: LIMIT, ..Options::default() },
			Path::new("/"),
			script.mode.as_deref(),
			&prompts,
		);

		let conversation = tokio::time::timeout(LIMIT * 2, conversation)
			.await
			.expect("the conversation ends in time")
			.expect("the conversation runs");

		for (index, (turn, recorded)) in conversation.turns.iter().zip(&script.turns).enumerate() {
			let (mut updates, permissions) = expected(&recorded.steps);

			// What the agent announces after `session/new` reaches the client with the first turn.
			if index == 0 {
				updates.splice(0..0, script.new_session.updates.iter().cloned());
			}

			let received: Vec<SessionUpdate> = turn
				.events
				.iter()
				.filter_map(|event| {
					return match event {
						Event::Update(update) => Some(update.clone()),
						Event::Permission(_) => None,
					};
				})
				.collect();

			assert_eq!(received, updates, "the updates of {} for {:?}", path.display(), recorded.prompt);
			assert_eq!(
				turn.events.len() - received.len(),
				permissions,
				"the permission requests of {}",
				path.display()
			);

			assert!(turn.result.is_ok(), "the turn of {} ends", path.display());
		}
	}
}

#[tokio::test]
async fn the_fake_agent_lists_and_replays_the_recorded_sessions() {
	for (path, script) in bundled_scripts() {
		let stored = script.stored_sessions.first().expect("a recording has a stored session");

		let replay = connect(fake_agent(&path), Options { timeout: LIMIT, ..Options::default() }, async |peer| {
			peer.initialize().await?;
			let listed = peer.list_sessions(&stored.working_directory).await?;
			drop(peer.take_events());

			peer.load_session(&listed[0].session_id, &stored.working_directory).await?;

			return Ok((listed, peer.take_events()));
		});

		let (listed, events) = tokio::time::timeout(LIMIT * 2, replay)
			.await
			.expect("the requests end in time")
			.expect("the requests succeed");

		let replayed: Vec<SessionUpdate> = events
			.into_iter()
			.filter_map(|event| {
				return match event {
					Event::Update(update) => Some(update),
					Event::Permission(_) => None,
				};
			})
			.collect();

		assert_eq!(listed.len(), 1);
		assert_eq!(listed[0].title, stored.title);
		assert_eq!(replayed, stored.history, "the replay of {}", path.display());
	}
}
