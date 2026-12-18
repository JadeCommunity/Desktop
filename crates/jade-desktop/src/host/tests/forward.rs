use rune::Env;
use tokio::sync::watch;

use super::support::PATIENCE;
use super::support::TestResult;
use crate::host::forward;
use crate::shell::ConnectionState;
use crate::shell::application;

const SIZE: (f32, f32) = (1120.0, 760.0);

#[tokio::test]
async fn forward_copies_each_state_of_the_connection_into_the_shell() -> TestResult {
	let application = application();
	let handle = application.handle();
	let mut runtime = application.headless_runtime(SIZE, Env::new(true, 1.0));

	let (sender, states) = watch::channel(ConnectionState::Connecting);
	let forwarding = tokio::spawn(forward(states, handle));

	for connection in [ConnectionState::Connected, ConnectionState::Reconnecting] {
		sender.send_replace(connection.clone());

		let mut seconds = 0.0;

		while runtime.state.connection != connection {
			assert!(seconds < PATIENCE.as_secs_f64(), "the shell never showed {connection:?}");

			seconds += 0.01;
			tokio::time::sleep(std::time::Duration::from_millis(10)).await;
			runtime.frame(seconds);
		}
	}

	forwarding.abort();

	return Ok(());
}
