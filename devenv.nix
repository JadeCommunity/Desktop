{ ... }: {
  # The first crate with a WebAssembly component, jade-plugin-acp, builds for this target (D-0032).
  languages.rust.targets = [ "wasm32-wasip2" ];
}
