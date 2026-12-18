use std::time::Duration;

use rune::Env;
use tokio::sync::watch;
use tokio::time::sleep;

use crate::controller::forward;
use crate::host::tests::support::PATIENCE;
use crate::host::tests::support::TestResult;
use crate::shell::ConnectionState;
use crate::shell::ShellState;
use crate::shell::application;

const SIZE: (f32, f32) = (1120.0, 760.0);

#[tokio::test]
async fn forward_copies_each_state_of_the_connection_into_the_shell() -> TestResult {
	let application = application();
	let handle = application.handle();
	let mut runtime = application.headless_runtime(SIZE, Env::new(true, 1.0));

	let (sender, states) = watch::channel(ConnectionState::Connecting);
	let forwarding = tokio::spawn(forward(states, handle, ShellState::show_connection));

	for connection in [ConnectionState::Connected, ConnectionState::Reconnecting] {
		sender.send_replace(connection.clone());

		let mut seconds = 0.0;

		while runtime.state.connection != connection {
			assert!(seconds < PATIENCE.as_secs_f64(), "the shell never showed {connection:?}");

			seconds += 0.01;
			sleep(Duration::from_millis(10)).await;
			runtime.frame(seconds);
		}
	}

	forwarding.abort();

	return Ok(());
}
