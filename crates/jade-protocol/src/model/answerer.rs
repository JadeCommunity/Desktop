use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// The client that answered a permission request or a question. The host
/// stamps it on the answer with the name that the client gave in
/// `initialize` (D-0097).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Answerer {
	/// The name of the client, when it gave one. Nothing checks it in M-0001
	/// (D-0048).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
}
