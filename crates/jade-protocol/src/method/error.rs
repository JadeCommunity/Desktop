use crate::ErrorObject;
use schemars::JsonSchema;
use schemars::Schema;
use schemars::SchemaGenerator;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::DeserializeOwned;
use serde::de::Error as _;
use serde::ser::Error as _;
use std::borrow::Cow;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;

/// The errors of a method that has no errors of its own. No value of it
/// exists, so its methods never run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoError(Infallible);

/// The errors of a method, as they travel in a JSON-RPC error object.
pub trait MethodError: Serialize + DeserializeOwned + Error {
	/// The code of the error object.
	fn code(&self) -> i64;

	/// The error object that carries this error: its code, its text as the
	/// message, and the error itself as the data.
	///
	/// # Errors
	///
	/// Returns an error when the error cannot be written as JSON.
	fn to_error_object(&self) -> Result<ErrorObject, serde_json::Error> {
		return Ok(ErrorObject::new(self.code(), self.to_string()).with_data(serde_json::to_value(self)?));
	}

	/// Reads this error from an error object. Returns `None` when the object
	/// is not one of the method's own errors, as for the errors that apply to
	/// every method, or a reason that a later version added.
	#[must_use]
	fn from_error_object(error: &ErrorObject) -> Option<Self> {
		let data = error.data.as_ref()?;

		return Self::deserialize(data)
			.ok()
			.filter(|method_error| method_error.code() == error.code);
	}
}

impl MethodError for NoError {
	fn code(&self) -> i64 {
		return crate::error_code::INTERNAL_ERROR;
	}
}

impl fmt::Display for NoError {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		return formatter.write_str("the method has no errors of its own");
	}
}

impl Error for NoError {}

impl Serialize for NoError {
	fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		return Err(S::Error::custom("the method has no errors of its own"));
	}
}

impl<'de> Deserialize<'de> for NoError {
	fn deserialize<D>(_deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		return Err(D::Error::custom("the method has no errors of its own"));
	}
}

impl JsonSchema for NoError {
	fn schema_name() -> Cow<'static, str> {
		return Cow::Borrowed("NoError");
	}

	fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
		return schemars::json_schema!({
			"description": "The method has no errors of its own, so no data matches.",
			"not": {},
		});
	}
}

/// Defines the errors of a method: an enum of reasons from
/// [`crate::method::reason`], tagged by the member `reason`.
macro_rules! method_error {
	(
		$(#[doc = $documentation:literal])*
		pub enum $name:ident {
			$($reason:ident,)+
		}
	) => {
		$(#[doc = $documentation])*
		#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema, thiserror::Error)]
		#[serde(tag = "reason", rename_all = "camelCase")]
		pub enum $name {
			$(
				#[error(transparent)]
				$reason($crate::method::reason::$reason),
			)+
		}

		impl $crate::method::MethodError for $name {
			fn code(&self) -> i64 {
				return match self {
					$(Self::$reason(_) => $crate::method::reason::$reason::CODE,)+
				};
			}
		}

		$(
			impl From<$crate::method::reason::$reason> for $name {
				fn from(reason: $crate::method::reason::$reason) -> Self {
					return Self::$reason(reason);
				}
			}
		)+
	};
}

pub(crate) use method_error;
