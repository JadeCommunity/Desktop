//! The host's side of the plugin API (D-0032).

/// Bindings generated from `wit/host.wit`, for the `server-entry` world: the
/// host implements the imported `programs` interface and calls the exported
/// `agents` interface.
pub mod bindings {
	wasmtime::component::bindgen!({
		path: "../../wit",
		world: "server-entry",
	});
}

#[cfg(test)]
mod tests {
	use wasmtime::Engine;
	use wasmtime::component::HasSelf;
	use wasmtime::component::Linker;

	use super::bindings::ServerEntry;
	use super::bindings::jade::host::programs::Failure;
	use super::bindings::jade::host::programs::Host;
	use super::bindings::jade::host::programs::Limits;
	use super::bindings::jade::host::programs::Output;

	struct Programs;

	impl Host for Programs {
		fn find(&mut self, _name: String) -> Option<String> {
			return None;
		}

		fn run(&mut self, _name: String, _arguments: Vec<String>, _limits: Limits) -> Result<Output, Failure> {
			return Err(Failure::NotDeclared);
		}
	}

	#[test]
	fn the_programs_interface_links() {
		let engine = Engine::default();
		let mut linker = Linker::<Programs>::new(&engine);

		ServerEntry::add_to_linker::<_, HasSelf<_>>(&mut linker, |programs| return programs)
			.expect("the programs interface links into a linker");
	}
}
