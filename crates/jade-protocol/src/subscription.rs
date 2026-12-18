use crate::Update;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// The method that starts a subscription to a topic.
pub const SUBSCRIBE_METHOD: &str = "subscribe";

/// The method that ends a subscription.
pub const UNSUBSCRIBE_METHOD: &str = "unsubscribe";

/// The notification that carries one update of a subscription.
pub const SUBSCRIPTION_UPDATE_METHOD: &str = "subscription/update";

/// The notification that tells the client a subscription ended on the host's
/// side, so no more updates come.
pub const SUBSCRIPTION_CLOSED_METHOD: &str = "subscription/closed";

/// The identifier of a subscription. The host picks it, and it is unique
/// within a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct SubscriptionIdentifier(pub u64);

/// The parameters of `subscribe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeParameters {
	/// The name of the topic: `session/<identifier>`, `index`, `agents` or
	/// `projects` (D-0083). [`crate::Topic`] reads and writes it.
	pub topic: String,

	/// The last sequence number the client saw on this topic (D-0041). The
	/// host sends the updates after it, or a snapshot when it no longer keeps
	/// them. Without it, the subscription starts with a snapshot (D-0083). A
	/// topic that has no snapshot yet sends only the updates published after
	/// the subscription starts, and refuses a number it no longer reaches.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub last_sequence: Option<u64>,
}

/// The result of `subscribe`. The host sends it before any update of the
/// subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeResult {
	pub subscription: SubscriptionIdentifier,

	/// The sequence number of the topic's newest update when the subscription
	/// started, or 0 when it has none. A subscription that starts with a
	/// snapshot starts from the snapshot's number.
	pub latest_sequence: u64,
}

/// The parameters of `unsubscribe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UnsubscribeParameters {
	pub subscription: SubscriptionIdentifier,
}

/// The parameters of the `subscription/update` notification. Sequence numbers
/// of a topic start at 1 and grow by one with each update (D-0041).
///
/// A snapshot carries the number of the newest update that it reflects, or 0
/// when there is none, and the updates after it follow.
///
/// The payload is an [`Update`] (D-0083). The host's topics of T-0005 still
/// carry any JSON, so they use `SubscriptionUpdate<serde_json::Value>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(rename = "SubscriptionUpdate")]
pub struct SubscriptionUpdate<Payload = Update> {
	pub subscription: SubscriptionIdentifier,
	pub sequence: u64,
	pub payload: Payload,
}

/// The parameters of the `subscription/closed` notification.
///
/// The host sends it when the client fell so far behind that the host no
/// longer keeps the updates it missed, on a topic that has no snapshot yet. A
/// topic with snapshots sends one instead. The client subscribes again and
/// gets a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionClosed {
	pub subscription: SubscriptionIdentifier,
}
