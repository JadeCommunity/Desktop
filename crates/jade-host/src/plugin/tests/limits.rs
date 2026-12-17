use super::support::Plugins;
use super::support::behavior_manifest;
use crate::plugin::CallError;
use crate::plugin::PluginHost;
use crate::plugin::PluginLimits;
use std::time::Duration;
use std::time::Instant;

const MEMORY_BYTES: usize = 32 * 1024 * 1024;

fn host(plugins: &Plugins) -> PluginHost {
	plugins.add_with_component("behavior", &behavior_manifest("behavior", "0.1.0", "\"programs\"", ""));

	return plugins.load_with(PluginLimits { memory_bytes: MEMORY_BYTES, call_duration: Duration::from_millis(300) });
}

#[test]
fn call_that_never_returns_stops_at_the_cpu_limit() {
	let plugins = Plugins::new();
	let host = host(&plugins);
	let start = Instant::now();

	let result = host.detect("behavior", "loop");

	assert!(matches!(result, Err(CallError::CpuLimit { .. })), "{result:?}");
	assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn host_answers_other_requests_after_a_call_that_never_returns() {
	let plugins = Plugins::new();
	plugins.add_with_component("other", &behavior_manifest("other", "0.1.0", "\"programs\"", ""));
	let host = host(&plugins);

	host.detect("behavior", "loop").expect_err("the call is stopped");

	let same = host.detect("behavior", "count").expect("the plugin answers again");
	let other = host.detect("other", "count").expect("the other plugin answers");

	assert_eq!(same.version.as_deref(), Some("1"));
	assert_eq!(other.version.as_deref(), Some("1"));
}

#[test]
fn instance_that_failed_a_call_is_replaced_by_a_new_one() {
	let plugins = Plugins::new();
	let host = host(&plugins);

	host.detect("behavior", "count").expect("the first call");
	host.detect("behavior", "loop").expect_err("the call is stopped");

	let plugin = host.plugin("behavior").expect("the plugin loaded");

	assert!(!plugin.has_instance());

	host.detect("behavior", "count").expect("the plugin answers again");

	assert_eq!(plugin.instantiation_count(), 2);
}

#[test]
fn call_that_allocates_past_the_cap_fails() {
	let plugins = Plugins::new();
	let host = host(&plugins);

	let result = host.detect("behavior", "allocate");

	assert!(matches!(result, Err(CallError::MemoryLimit { limit: MEMORY_BYTES })), "{result:?}");
}

#[test]
fn host_keeps_running_after_a_call_that_allocates_too_much() {
	let plugins = Plugins::new();
	let host = host(&plugins);

	host.detect("behavior", "allocate").expect_err("the call fails");

	let status = host.detect("behavior", "count").expect("the plugin answers again");

	assert_eq!(status.version.as_deref(), Some("1"));
}

#[test]
fn call_within_the_memory_cap_succeeds() {
	let plugins = Plugins::new();
	plugins.add_with_component("behavior", &behavior_manifest("behavior", "0.1.0", "\"programs\"", ""));
	let host =
		plugins.load_with(PluginLimits { memory_bytes: 512 * 1024 * 1024, call_duration: Duration::from_secs(30) });

	let status = host.detect("behavior", "allocate").expect("the allocation fits");

	assert_eq!(status.version.as_deref(), Some("268435456"));
}
