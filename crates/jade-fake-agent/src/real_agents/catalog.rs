use agent_client_protocol::AcpAgent;
use agent_client_protocol::Error;
use std::env;
use std::path::Path;

/// A real agent that Jade supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealAgent {
	/// The name of the agent and of its script file, without the extension.
	pub name: &'static str,

	pub display_name: &'static str,

	/// The program of the agent itself. The agent counts as installed when it is on the `PATH`.
	pub executable: &'static str,

	/// The command that starts the agent's ACP adapter. The adapters are the versions of the ACP Registry.
	/// `bunx` runs them without installing anything.
	pub command: &'static [&'static str],
}

/// The four agents of D-0047.
pub const CATALOG: [RealAgent; 4] = [
	RealAgent {
		name: "claude-code",
		display_name: "Claude Code",
		executable: "claude",
		command: &["bunx", "@agentclientprotocol/claude-agent-acp@0.118.1"],
	},
	RealAgent {
		name: "codex",
		display_name: "Codex",
		executable: "codex",
		command: &["bunx", "@agentclientprotocol/codex-acp@2.16.1"],
	},
	RealAgent { name: "opencode", display_name: "OpenCode", executable: "opencode", command: &["opencode", "acp"] },
	RealAgent { name: "pi", display_name: "Pi", executable: "pi", command: &["bunx", "pi-acp@0.0.36"] },
];

impl RealAgent {
	/// The agent called `name`.
	#[must_use]
	pub fn named(name: &str) -> Option<&'static Self> {
		return CATALOG.iter().find(|agent| return agent.name == name);
	}

	/// Whether the agent's program is on the `PATH`.
	#[must_use]
	pub fn is_installed(&self) -> bool {
		return on_path(self.executable);
	}

	/// The program that starts the adapter, when it is not on the `PATH`.
	#[must_use]
	pub fn missing_launcher(&self) -> Option<&'static str> {
		return self.command.first().copied().filter(|program| return !on_path(program));
	}

	/// The adapter as a transport.
	///
	/// # Errors
	///
	/// Returns an error when the command cannot be parsed, which the catalog prevents.
	pub fn launch(&self) -> Result<AcpAgent, Error> {
		return AcpAgent::from_args(self.command.iter().copied());
	}
}

fn on_path(program: &str) -> bool {
	let Some(paths) = env::var_os("PATH") else {
		return false;
	};

	return env::split_paths(&paths).any(|directory| return Path::new(&directory).join(program).is_file());
}
