use std::io;
use std::io::Write;
use std::process::ExitCode;

use jade_client::ClientConfiguration;
use jade_protocol::location::default_state_directory;
use rune::AppHandle;
use tokio::runtime::Builder;
use tokio::sync::mpsc;

use crate::controller::control;
use crate::controller::forward;
use crate::host::CLIENT_NAME;
use crate::host::HostConnection;
use crate::host::HostProcess;
use crate::shell::ConnectionState;
use crate::shell::FileDialogs;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::PreferenceFile;
use crate::shell::ShellState;
use crate::shell::application;
use crate::shell::preference_path;

/// Opens the window, connects to the local host behind it, and returns when the window closes. A host that
/// the application started keeps running.
pub fn run() -> ExitCode {
	let runtime = match Builder::new_multi_thread().enable_all().build() {
		Ok(runtime) => runtime,
		Err(error) => {
			// Nothing is left to report a failed write to.
			let _ = writeln!(io::stderr().lock(), "jade-desktop: cannot start the runtime: {error}");

			return ExitCode::FAILURE;
		}
	};

	let (outbox, intents) = Outbox::channel();
	let mut state = ShellState { outbox, file_dialogs: FileDialogs::from_environment(), ..ShellState::default() };

	if let Some(path) = preference_path(&state.profile) {
		let (file, preferences) = PreferenceFile::open(path);

		state.restore_preferences(file, preferences);
	}

	// The window's buttons and the panels it opens take the mode of the file from the start, as the view does.
	let color_scheme = state.appearance.color_scheme();
	let application = application().with_state(state).color_scheme(color_scheme);
	let _runtime_context = runtime.enter();
	let _connection = connect(&application.handle(), intents);

	application.run();

	return ExitCode::SUCCESS;
}

fn connect(shell: &AppHandle<ShellState>, intents: mpsc::UnboundedReceiver<Intent>) -> Option<HostConnection> {
	let Some(state_directory) = default_state_directory() else {
		shell.update(|state, _| {
			state.connection = ConnectionState::HostDidNotStart {
				reason: "no state directory: set XDG_STATE_HOME or HOME".to_owned(),
				log_file: None,
			};
		});

		return None;
	};

	let configuration = ClientConfiguration {
		name: Some(CLIENT_NAME.to_owned()),
		..ClientConfiguration::in_state_directory(&state_directory)
	};

	let connection = HostConnection::start(configuration, HostProcess::beside_application(state_directory));

	tokio::spawn(forward(connection.watch(), shell.clone(), ShellState::show_connection));
	tokio::spawn(control(connection.client().clone(), intents, shell.clone()));

	return Some(connection);
}
