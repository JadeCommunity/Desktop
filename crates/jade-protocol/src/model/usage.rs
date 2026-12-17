use crate::SessionIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// An amount of money.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Cost {
	pub amount: f64,

	/// The code of the currency, as in ISO 4217, such as `USD`.
	pub currency: String,
}

/// What a session used, as far as the agent reports it (D-0040). Each field is
/// left out when the agent does not report it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
	/// The tokens that the context of the session holds.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub used_tokens: Option<u64>,

	/// The tokens that the context of the model holds at most.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub context_window: Option<u64>,

	/// What the session cost so far.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub cost: Option<Cost>,
}

/// The update of kind `session/usage`: replaces the usage of the session
/// whole.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UsageUpdate {
	pub session: SessionIdentifier,
	pub usage: Usage,
}
