//! The rules of a list, on recorded updates and no connection.

use super::support::AGENT_INSTALLED;
use super::support::AGENT_LIST;
use super::support::INDEX_SNAPSHOT;
use super::support::SESSION_ACTIVE;
use super::support::SESSION_LIST;
use super::support::SESSION_NEW;
use super::support::SESSION_REMOVED;
use super::support::SESSION_SETTLED;
use super::support::SESSION_WAITING;
use super::support::SESSION_WORKING;
use super::support::change;
use super::support::value;
use crate::Change;
use crate::ListError;
use crate::ListStatus;
use crate::Listing;
use crate::Loaded;
use crate::SubscriptionError;
use crate::lists::keeper::Keeper;
use crate::lists::keeper::Outcome;
use crate::lists::keeper::fail;
use jade_protocol::Agent;
use jade_protocol::AgentListResult;
use jade_protocol::AgentState;
use jade_protocol::Session;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionListResult;
use jade_protocol::SessionState;
use serde_json::from_value;
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

/// The recorded list of sessions, as the list method returns it, with
/// `sequence` in place of the recorded one.
fn sessions_at(sequence: u64) -> Result<Loaded<Session>, Box<dyn Error>> {
	let result: SessionListResult = from_value(value(SESSION_LIST)?)?;

	return Ok(Loaded { entries: result.sessions, sequence });
}

/// A listing that took the recorded list of sessions at `sequence`.
fn live_sessions(sequence: u64) -> Result<(Keeper<Session>, Listing<Session>), Box<dyn Error>> {
	let mut keeper = Keeper::new();
	let mut listing = Listing::empty();

	keeper.load(&mut listing, sessions_at(sequence)?);

	return Ok((keeper, listing));
}

fn state_of(listing: &Listing<Session>, identifier: &str) -> Option<SessionState> {
	return listing
		.entries
		.iter()
		.find(|session| return session.identifier == SessionIdentifier::new(identifier))
		.map(|session| return session.state.clone());
}

#[test]
fn lists_start_loading_and_empty() {
	let listing = Listing::<Session>::empty();

	assert_eq!(listing.entries, []);
	assert_eq!(listing.status, ListStatus::Loading);
}

#[test]
fn lists_take_the_list_of_the_host() -> TestResult {
	let (_, listing) = live_sessions(3)?;

	assert_eq!(listing.status, ListStatus::Ready);
	assert_eq!(listing.entries.len(), 1);
	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Active));

	return Ok(());
}

#[test]
fn lists_follow_a_turn() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	let outcome = keeper.receive(&mut listing, 4, change(SESSION_WORKING)?);
	assert_eq!(outcome, Outcome { changed: true, gap: false });
	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Working));

	keeper.receive(&mut listing, 5, change(SESSION_ACTIVE)?);
	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Active));

	return Ok(());
}

#[test]
fn lists_add_a_session_that_enters_the_index() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	keeper.receive(&mut listing, 4, change(SESSION_NEW)?);

	let identifiers: Vec<&str> = listing
		.entries
		.iter()
		.map(|session| return session.identifier.as_str())
		.collect();

	assert_eq!(identifiers, ["session-1", "session-2"]);

	return Ok(());
}

#[test]
fn lists_mark_a_session_that_waits_for_the_person() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;
	assert!(!listing.entries[0].waiting_for_person);

	keeper.receive(&mut listing, 4, change(SESSION_WAITING)?);

	assert!(listing.entries[0].waiting_for_person);
	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Active));

	return Ok(());
}

#[test]
fn lists_settle_a_session() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	keeper.receive(&mut listing, 4, change(SESSION_SETTLED)?);

	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Settled));

	return Ok(());
}

#[test]
fn lists_remove_a_session_that_leaves_the_index() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	keeper.receive(&mut listing, 4, change(SESSION_REMOVED)?);

	assert_eq!(listing.entries, []);

	return Ok(());
}

#[test]
fn lists_install_an_agent() -> TestResult {
	let result: AgentListResult = from_value(value(AGENT_LIST)?)?;
	let mut keeper = Keeper::<Agent>::new();
	let mut listing = Listing::empty();

	keeper.load(&mut listing, Loaded { entries: result.agents, sequence: result.sequence });

	let claude = &listing.entries[0];
	assert_eq!((&claude.state, &claude.version), (&AgentState::Missing, &None));

	keeper.receive(&mut listing, 3, change(AGENT_INSTALLED)?);

	let claude = &listing.entries[0];
	assert_eq!(claude.state, AgentState::Installed);
	assert_eq!(claude.version.as_deref(), Some("2.1.332"));
	assert_eq!(listing.entries.len(), 2, "the other agent stays");

	return Ok(());
}

#[test]
fn lists_do_not_apply_an_update_after_a_gap() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(20)?;
	let before = listing.clone();

	let outcome = keeper.receive(&mut listing, 23, change(SESSION_WORKING)?);

	assert_eq!(outcome, Outcome { changed: false, gap: true });
	assert_eq!(listing, before);

	return Ok(());
}

#[test]
fn lists_ignore_an_update_they_already_hold() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(20)?;
	let before = listing.clone();

	let outcome = keeper.receive(&mut listing, 20, change(SESSION_WORKING)?);

	assert_eq!(outcome, Outcome::default());
	assert_eq!(listing, before);

	return Ok(());
}

#[test]
fn lists_count_an_update_of_an_unknown_kind_in_the_sequence() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	keeper.receive(&mut listing, 4, Change::Nothing);
	let outcome = keeper.receive(&mut listing, 5, change(SESSION_WORKING)?);

	assert!(!outcome.gap);
	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Working));

	return Ok(());
}

#[test]
fn lists_report_no_change_for_an_entry_that_stays_the_same() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	keeper.receive(&mut listing, 4, change(SESSION_WORKING)?);
	let outcome = keeper.receive(&mut listing, 5, change(SESSION_WORKING)?);

	assert_eq!(outcome, Outcome::default());

	return Ok(());
}

#[test]
fn lists_wait_for_the_list_before_they_apply_updates() -> TestResult {
	let mut keeper = Keeper::<Session>::new();
	let mut listing = Listing::empty();

	// The updates 3 and 4 came before the list, which holds up to 3.
	assert_eq!(keeper.receive(&mut listing, 3, change(SESSION_WORKING)?), Outcome::default());
	assert_eq!(keeper.receive(&mut listing, 4, change(SESSION_SETTLED)?), Outcome::default());
	assert_eq!(listing.entries, []);

	keeper.load(&mut listing, sessions_at(3)?);

	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Settled));
	assert_eq!(listing.status, ListStatus::Ready);

	return Ok(());
}

#[test]
fn lists_find_a_gap_between_the_list_and_the_updates_that_waited() -> TestResult {
	let mut keeper = Keeper::<Session>::new();
	let mut listing = Listing::empty();

	keeper.receive(&mut listing, 6, change(SESSION_WORKING)?);

	let outcome = keeper.load(&mut listing, sessions_at(3)?);

	assert!(outcome.gap);

	return Ok(());
}

#[test]
fn lists_replace_the_entries_with_a_snapshot_of_any_sequence() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(20)?;

	// The host restarted, so its numbers start over.
	let outcome = keeper.receive(&mut listing, 1, change(INDEX_SNAPSHOT)?);

	assert!(outcome.changed);
	assert_eq!(listing.entries.len(), 1);
	assert_eq!(listing.entries[0].identifier, SessionIdentifier::new("session-5"));

	keeper.receive(&mut listing, 2, change(SESSION_NEW)?);
	assert_eq!(listing.entries.len(), 2, "the updates after the snapshot follow it");

	return Ok(());
}

#[test]
fn lists_take_a_snapshot_in_place_of_the_list() -> TestResult {
	let mut keeper = Keeper::<Session>::new();
	let mut listing = Listing::empty();

	keeper.receive(&mut listing, 1, change(INDEX_SNAPSHOT)?);
	let outcome = keeper.load(&mut listing, sessions_at(1)?);

	assert_eq!(outcome, Outcome::default(), "the list that comes after a snapshot is not needed");
	assert_eq!(listing.entries[0].identifier, SessionIdentifier::new("session-5"));

	return Ok(());
}

#[test]
fn lists_keep_their_entries_while_they_wait_for_a_new_snapshot() -> TestResult {
	let (mut keeper, mut listing) = live_sessions(3)?;

	keeper.restart(&mut listing);

	assert_eq!(listing.status, ListStatus::Loading);
	assert_eq!(listing.entries.len(), 1);

	keeper.receive(&mut listing, 9, change(SESSION_WORKING)?);
	assert_eq!(state_of(&listing, "session-1"), Some(SessionState::Active), "an update waits for the list");

	return Ok(());
}

#[test]
fn lists_stop_with_the_reason() -> TestResult {
	let (_, mut listing) = live_sessions(3)?;

	let outcome = fail(&mut listing, ListError::Subscription(SubscriptionError::Stopped));

	assert!(outcome.changed);
	assert_eq!(listing.status, ListStatus::Failed(ListError::Subscription(SubscriptionError::Stopped)));
	assert_eq!(listing.entries.len(), 1, "the entries stay");

	return Ok(());
}
