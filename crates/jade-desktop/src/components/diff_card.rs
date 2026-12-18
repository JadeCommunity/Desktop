use rune::El;
use rune_kit::diff::DiffState;
use rune_kit::diff::DiffView;

use crate::theme::Dark;
use crate::theme::dark;

/// Reads the state of a diff from the state of the application.
type Get<S> = Box<dyn Fn(&S) -> &DiffState>;

/// Changes the state of a diff in the state of the application.
type GetMut<S> = Box<dyn Fn(&mut S) -> &mut DiffState>;

/// A change to one file, as a card: its path and the lines it added and removed, which opens on the lines themselves
/// with rune-kit's `DiffView`.
///
/// The card keeps no scroll of its own, so it grows with its lines inside the transcript.
pub struct DiffCard<S> {
	key: String,
	get: Get<S>,
	get_mut: GetMut<S>,
}

impl<S> DiffCard<S>
where
	S: 'static,
{
	/// A card keyed `key`, whose state `get` and `get_mut` find in the state of the application.
	#[must_use]
	pub fn new(
		key: impl Into<String>,
		get: impl Fn(&S) -> &DiffState + 'static,
		get_mut: impl Fn(&mut S) -> &mut DiffState + 'static,
	) -> Self {
		return Self { key: key.into(), get: Box::new(get), get_mut: Box::new(get_mut) };
	}

	#[must_use]
	pub fn build(self, state: &S) -> El {
		let Dark { theme, kit } = dark();
		let Self { key, get, get_mut } = self;

		let view = DiffView::new(move |state: &S| return get(state), move |state: &mut S| return get_mut(state))
			.key(key)
			.whole(true)
			.sticky_headers(false)
			.build(state, kit);

		return view.w_full().radius(theme.radii.large).clip_rounded(theme.radii.large);
	}
}
