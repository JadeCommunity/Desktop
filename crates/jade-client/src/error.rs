use jade_protocol::ErrorObject;
use jade_protocol::NoCommonVersion;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RequestError<E> {
	/// The host answered with one of the method's own errors.
	#[error(transparent)]
	Method(E),

	/// The host answered with an error that the method does not declare, such
	/// as one that applies to every method.
	#[error("the host answered with an error: {0}")]
	Host(ErrorObject),

	/// The host restarted after the client sent the request, so the client
	/// does not know whether the host ran it, and does not send it again
	/// (D-0081). The caller decides what to do.
	#[error("the host restarted before it answered, and the request was not sent again")]
	HostRestarted,

	/// The client and the host share no protocol version.
	#[error(transparent)]
	VersionNotSupported(NoCommonVersion),

	/// The connection task ended, which happens only when the runtime shuts
	/// down.
	#[error("the client stopped")]
	Stopped,

	/// The parameters cannot be written as JSON.
	#[error("the parameters cannot be written as JSON: {0}")]
	InvalidParameters(serde_json::Error),

	/// The host's result does not have the shape that the method declares.
	#[error("the result does not have the shape of the method's result: {0}")]
	InvalidResult(serde_json::Error),
}

/// Why a subscription ended. After one of these, `next` gives no more updates.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SubscriptionError {
	/// The host refused the subscription, as for a topic it does not have.
	#[error("the host refused the subscription: {0}")]
	Rejected(ErrorObject),

	/// The client and the host share no protocol version.
	#[error(transparent)]
	VersionNotSupported(NoCommonVersion),

	/// The connection task ended, which happens only when the runtime shuts
	/// down.
	#[error("the client stopped")]
	Stopped,
}
