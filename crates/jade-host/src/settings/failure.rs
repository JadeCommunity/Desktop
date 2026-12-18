use crate::session_store::StoreError;
use crate::socket::MethodFailure;
use jade_protocol::ErrorObject;
use jade_protocol::SettingSetError;
use jade_protocol::error_code;
use thiserror::Error;

/// Why `setting/set` failed: the host refused the change with one of the
/// method's own errors, or the database failed.
#[derive(Debug, Error)]
pub enum SettingFailure {
	/// A reason that the method declares, which the client can act on.
	#[error(transparent)]
	Rejected(SettingSetError),

	#[error(transparent)]
	Store(#[from] StoreError),
}

impl MethodFailure for SettingFailure {
	fn into_error_object(self) -> ErrorObject {
		return match self {
			Self::Rejected(error) => error.into_error_object(),
			Self::Store(error) => ErrorObject::new(error_code::INTERNAL_ERROR, error.to_string()),
		};
	}
}
