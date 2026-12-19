//! The shell of the desktop application: a sidebar with the sessions of the profile grouped by
//! state, and a main area (D-0091).
//!
//! The views draw `ShellState`, plain data that this crate owns (D-0082). `crate::host` fills the state of the
//! connection, and `crate::controller` fills the sessions, projects and agents from the lists of `jade-client`. The
//! fixtures stand in for them in the stories and the tests.

pub use age::age;
pub use agent::Agent;
pub use application::application;
pub use application::window_chrome;
pub use asks::Answer;
pub use asks::AnswerDelivery;
pub use asks::AskForm;
pub use clock::system_now;
pub use composer::Composer;
pub use composer::Delivery;
pub use connection::ConnectionState;
pub use diffs::DiffStates;
pub use file_dialogs::FileDialogs;
pub use main_view::MainView;
pub use main_view::NewSession;
pub use main_view::NewSessionList;
pub use main_view::NewSessionPhase;
pub use main_view::OpenSession;
pub use main_view::SessionOverlay;
pub use model_pick::DEFAULT_EFFORT;
pub use model_pick::DEFAULT_MODEL;
pub use model_pick::ModelPick;
pub use model_pick::StartingModel;
pub use options::option_choices;
pub use outbox::Intent;
pub use outbox::Outbox;
pub use preferences::PreferenceFile;
pub use preferences::Preferences;
pub use preferences::preference_path;
pub use preferences::preference_path_in;
pub use reply::Refusal;
pub use reply::Reply;
pub use session::LOCAL_HOST;
pub use session::SessionGroup;
pub use session::session_title;
pub use settings::STANDARD_KEYS;
pub use settings::SettingField;
pub use settings::SettingKey;
pub use settings::SettingsWindow;
pub use settings::setting_text;
pub use state::ShellState;
pub use transcript::Step;
pub use transcript::TurnView;
pub use transcript::duration_words;
pub use transcript::is_running;
pub use transcript::prompt_text;
pub use transcript::times_of;
pub use transcript::turns;
pub use usage::compact;
pub use usage::usage_words;
pub use view::view;

mod age;
mod agent;
mod application;
mod asks;
mod clock;
mod composer;
mod connection;
mod diffs;
mod file_dialogs;
mod main_view;
mod model_pick;
mod new_session;
mod options;
mod outbox;
mod preferences;
mod reply;
mod session;
mod session_actions;
mod settings;
mod state;
mod transcript;
mod usage;
mod view;

#[cfg(any(test, feature = "playground"))]
pub mod fixtures;

#[cfg(test)]
mod tests;
