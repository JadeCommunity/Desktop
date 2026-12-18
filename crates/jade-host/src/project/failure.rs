use crate::session_store::StoreError;
use crate::socket::MethodFailure;
use jade_protocol::ErrorObject;
use jade_protocol::error_code;
use jade_protocol::method::MethodError;
use thiserror::Error;

/// Why a method of the projects failed: the host refused it with one of the
/// method's own errors, or the database failed.
#[derive(Debug, Error)]
pub enum ProjectFailure<E>
where
	E: MethodError,
{
	/// A reason that the method declares, which the client can act on.
	#[error(transparent)]
	Rejected(E),

	#[error(transparent)]
	Store(#[from] StoreError),
}

impl<E> MethodFailure for ProjectFailure<E>
where
	E: MethodError,
{
	fn into_error_object(self) -> ErrorObject {
		return match self {
			Self::Rejected(error) => error.into_error_object(),
			Self::Store(error) => ErrorObject::new(error_code::INTERNAL_ERROR, error.to_string()),
		};
	}
}
