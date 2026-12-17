//! Error codes of JSON-RPC 2.0 and of this protocol.
//!
//! The protocol's own codes sit in the range that JSON-RPC 2.0 reserves for
//! implementations, from -32000 to -32099.

/// The frame holds text that is not JSON.
pub const PARSE_ERROR: i64 = -32700;

/// The JSON is not a valid JSON-RPC 2.0 message.
pub const INVALID_REQUEST: i64 = -32600;

/// The host has no such method.
pub const METHOD_NOT_FOUND: i64 = -32601;

/// The parameters of the method are not valid.
pub const INVALID_PARAMS: i64 = -32602;

/// The host failed while it ran the method.
pub const INTERNAL_ERROR: i64 = -32603;

/// The client and the host share no protocol version. The error's data names
/// both ranges.
pub const NO_COMMON_VERSION: i64 = -32000;

/// The client sent a request before `initialize`.
pub const NOT_INITIALIZED: i64 = -32001;

/// The client sent a binary frame, and no streams exist yet (D-0053).
pub const BINARY_FRAMES_UNSUPPORTED: i64 = -32002;

/// A request used an idempotency key that another request already used.
pub const IDEMPOTENCY_KEY_REUSED: i64 = -32003;

/// The host has no topic with that name.
pub const UNKNOWN_TOPIC: i64 = -32004;

/// The host no longer keeps the updates that the client missed. The client
/// needs a snapshot instead.
pub const RESYNCHRONIZATION_REQUIRED: i64 = -32005;
