//! Bindings generated from `wit/host.wit`, for the `server-entry` world.
//!
//! The host implements the imported `programs` interface and calls the
//! exported `agents` interface. Both are async, so a plugin that waits in a function of
//! the host holds no thread (D-0087).

wasmtime::component::bindgen!({
	path: "../../wit",
	world: "server-entry",
	imports: { default: async },
	exports: { default: async },
});
