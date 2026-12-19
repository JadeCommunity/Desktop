//! The Plugins page: a row for each plugin, with its agent's mark, name and state and its version. A row opens the page
//! of its plugin.

use jade_protocol::AgentState;
use jade_protocol::PluginIdentifier;
use jade_protocol::PluginSettings;
use rune::El;
use rune::Tx;
use rune::col;
use rune::el;

use super::BACK_KEY;
use super::Page;
use super::quiet;
use super::title;
use crate::components::ListRow;
use crate::shell::Agent;
use crate::shell::SettingsPage;
use crate::shell::ShellState;
use crate::theme::Theme;

/// The list of the plugins, as the host lists their settings.
pub(super) fn page(state: &ShellState, theme: &Theme) -> Page {
	let header = vec![title(theme, SettingsPage::Plugins { open: None }.title())];

	if state.settings.is_empty() {
		return Page {
			header,
			body: vec![quiet(theme, "settings/plugins/none", "The host has not sent the plugins yet")],
		};
	}

	let mut rows = Vec::with_capacity(state.settings.len() * 2);

	for plugin in &state.settings {
		if !rows.is_empty() {
			rows.push(el().w_full().h(theme.sizes.divider).fill(theme.colors.border_subtle));
		}

		rows.push(plugin_row(state, plugin, theme));
	}

	// The rows reach into the padding of the page, so that their marks and words line up with the title and only the
	// surface of a row under the pointer goes past them.
	let list = col()
		.key("settings/plugins")
		.role("list")
		.label("Plugins")
		.mx(-theme.spacing.small)
		.children(rows);

	return Page { header, body: vec![list] };
}

/// The key of the row of `plugin`, where the focus goes back from the page of the plugin.
pub(super) fn row_key(plugin: &PluginIdentifier) -> String {
	return ["settings/plugins/", plugin.as_str()].concat();
}

/// The agent that `plugin` declares, whose name, mark and state its row and its page show.
pub(super) fn agent_of<'state>(state: &'state ShellState, plugin: &PluginIdentifier) -> Option<&'state Agent> {
	return state.agents.iter().find(|agent| return agent.plugin == *plugin);
}

/// The plugin: built in, as every plugin of M-0001 is (D-0102), and its version.
pub(super) fn plugin_words(plugin: &PluginSettings) -> String {
	if plugin.built_in {
		return format!("Built in · {}", plugin.version);
	}

	return format!("Version {}", plugin.version);
}

/// Whether the agent can start a session, and what it needs when it cannot.
pub(super) fn state_words(agent: &Agent) -> String {
	let state = match &agent.state {
		AgentState::Installed => "Installed",
		AgentState::Missing => "Not installed",
		AgentState::SignInRequired => "Needs a sign-in",
		AgentState::VersionUnsupported => "This version is not supported",
		AgentState::Unknown(_) => "In a state that this version does not know",
	};

	let detail = match &agent.state {
		AgentState::Installed => agent.version.as_deref(),
		_ => agent.hint.as_deref(),
	};

	return detail.map_or_else(|| return state.to_owned(), |detail| return [state, " · ", detail].concat());
}

/// Whether the state of the agent asks the person to act before it can start a session, which its words say in the
/// warning colour.
pub(super) const fn needs_the_person(agent: &Agent) -> bool {
	return matches!(agent.state, AgentState::Missing | AgentState::SignInRequired | AgentState::VersionUnsupported);
}

/// The row of a plugin. A plugin without an agent shows its identifier, with no mark and no state.
fn plugin_row(state: &ShellState, plugin: &PluginSettings, theme: &Theme) -> El {
	let agent = agent_of(state, &plugin.plugin);
	let name = agent.map_or(plugin.plugin.as_str(), |agent| return agent.name.as_str());
	let mut row = ListRow::new(row_key(&plugin.plugin), name)
		.mark(agent.and_then(|agent| return agent.icon.clone()))
		.note(plugin_words(plugin))
		.opens_a_page();

	if let Some(agent) = agent {
		row = row.description(state_words(agent)).warning(needs_the_person(agent));
	}

	let opening = plugin.plugin.clone();

	return row
		.on_press(move |state: &mut ShellState, transaction: &mut Tx| {
			state.show_settings_page(SettingsPage::Plugins { open: Some(opening.clone()) });
			transaction.focus(BACK_KEY, transaction.by_keys());
		})
		.build(theme);
}
