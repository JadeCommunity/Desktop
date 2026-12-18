use rune::El;

/// The window: `content`, with the overlays that its views opened over it, such as menus, lists and dialogs.
///
/// A view builds each overlay into a layer that it passes down, and the window puts the layer on top here.
#[must_use]
pub fn with_overlays(content: El, overlays: Vec<El>) -> El {
	return rune_kit::root(content, overlays);
}
