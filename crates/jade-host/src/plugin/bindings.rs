//! Bindings generated from `wit/host.wit`, for the `server-entry` world: the
//! host implements the imported `programs` interface and calls the exported
//! `agents` interface.

wasmtime::component::bindgen!({
	path: "../../wit",
	world: "server-entry",
});
