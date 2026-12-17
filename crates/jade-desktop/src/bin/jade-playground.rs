//! Opens Rune's Playground on the stories of the theme.
//!
//! `jade-playground --playground` shows the list. `jade-playground --playground "Controls/Switch"
//! --snap switch.png` renders one story to a PNG without a window, and `--list-stories` lists them.

fn main() {
	jade_desktop::playground::application().run();
}
