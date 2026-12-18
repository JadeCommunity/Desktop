use super::recording::RECORDINGS;
use super::recording::bless;
use super::recording::play;
use super::recording::start_arguments;
use serde_json::Value;
use serde_json::json;

#[test]
fn recordings_translate_to_the_expected_actions() {
	if std::env::var_os("JADE_BLESS_RECORDINGS").is_some() {
		for name in RECORDINGS {
			bless(name);
		}

		return;
	}

	for name in RECORDINGS {
		for (index, step) in play(name).iter().enumerate() {
			let expected = step
				.event
				.get("actions")
				.unwrap_or_else(|| panic!("{name}, event {index}: no expected actions"));

			let actual = serde_json::to_value(&step.actions).expect("actions encode");

			assert_eq!(&actual, expected, "{name}, event {index}");
		}
	}
}

#[test]
fn recordings_start_with_the_arguments_that_they_expect() {
	for name in RECORDINGS {
		let first = &play(name)[0];
		let expected = first
			.event
			.get("arguments")
			.unwrap_or_else(|| panic!("{name}: no expected arguments"));

		assert_eq!(&json!(start_arguments(name)), expected, "{name}");
	}
}

#[test]
fn recordings_write_what_a_working_client_wrote() {
	for name in RECORDINGS {
		for (index, step) in play(name).iter().enumerate() {
			let Some(sent) = step.event.get("sent") else {
				continue;
			};

			let written: Vec<Value> = step
				.actions
				.iter()
				.filter_map(|action| {
					return match action {
						crate::action::Action::Write(frame) => Some(frame.clone()),
						_ => None,
					};
				})
				.collect();

			assert_eq!(written, std::slice::from_ref(sent), "{name}, event {index}");
		}
	}
}
