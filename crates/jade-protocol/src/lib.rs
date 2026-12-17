//! Wire types of the host protocol (D-0029, D-0035, D-0041, D-0053).
//!
//! A connection carries frames. A text frame holds one JSON-RPC 2.0 message.
//! A binary frame is reserved for streams (M-0002). The first request of a
//! connection is `initialize`, where both sides agree on a protocol version
//! and exchange their capabilities.

pub use self::frame::Frame;
pub use self::frame::FrameError;
pub use self::frame::HEADER_LENGTH;
pub use self::frame::MAXIMUM_PAYLOAD_LENGTH;
pub use self::frame::read_frame;
pub use self::frame::write_frame;
pub use self::initialize::Capabilities;
pub use self::initialize::INITIALIZE_METHOD;
pub use self::initialize::InitializeParameters;
pub use self::initialize::InitializeResult;
pub use self::initialize::NoCommonVersion;
pub use self::initialize::ProtocolVersion;
pub use self::initialize::SUPPORTED_VERSIONS;
pub use self::initialize::VersionRange;
pub use self::message::ErrorObject;
pub use self::message::Message;
pub use self::message::Notification;
pub use self::message::Request;
pub use self::message::RequestIdentifier;
pub use self::message::Response;
pub use self::message::ResponsePayload;
pub use self::subscription::SUBSCRIBE_METHOD;
pub use self::subscription::SUBSCRIPTION_CLOSED_METHOD;
pub use self::subscription::SUBSCRIPTION_UPDATE_METHOD;
pub use self::subscription::SubscribeParameters;
pub use self::subscription::SubscribeResult;
pub use self::subscription::SubscriptionClosed;
pub use self::subscription::SubscriptionIdentifier;
pub use self::subscription::SubscriptionUpdate;
pub use self::subscription::UNSUBSCRIBE_METHOD;
pub use self::subscription::UnsubscribeParameters;

pub mod error_code;

mod frame;
mod initialize;
mod message;
mod subscription;

#[cfg(test)]
mod tests;
