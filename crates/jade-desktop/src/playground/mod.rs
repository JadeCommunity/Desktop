//! Stories for Rune's Playground: the tokens, Jade's components and the main `rune-kit` components in Jade's theme.
//!
//! The shell stories show the window in each state of T-0016. The application around the stories is empty. The Playground (`--playground`, or ⌘⇧D) is the
//! gallery: it browses the stories, picks a size and reduced motion, and renders a story to a PNG
//! by its path. Its own chrome follows Rune's tokens. The stories draw with Jade's.

use rune::App;
use rune::AppSpec;
use rune::Playground;

use self::context::frame;
use self::context::story_theme;
use crate::icons::install;
use crate::theme::Typography;
use crate::theme::install_fonts;

mod components;
mod context;
mod icons;
mod jade_components;
mod shell;
mod tokens;

#[cfg(test)]
mod tests;

/// The top-level groups of the Playground's list, in order.
const GROUPS: &[&str] =
	&["Tokens", "Components", "Controls", "Inputs", "Feedback", "Containers", "Shell", "Session", "Icons"];

/// Jade's application with the Playground attached.
#[must_use]
pub fn application() -> App<()> {
	let typography = Typography::standard();

	install();
	install_fonts();

	return App::new(AppSpec {
		families: (typography.interface_family, typography.monospace_family),
		..AppSpec::new("Jade Playground", (1120.0, 800.0), || (), |(), context| frame(story_theme(context), rune::el()))
	})
	.playground(stories());
}

/// Every story, grouped as `GROUPS` lists them.
fn stories() -> Playground<()> {
	let playground = Playground::<()>::new().group_order(GROUPS);
	let playground = tokens::add(playground);

	let playground = jade_components::add(playground);
	let playground = components::add(playground);
	let playground = shell::add(playground);

	return icons::add(playground);
}
