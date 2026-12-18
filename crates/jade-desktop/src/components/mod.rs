//! Jade's components: a thin layer over the controls of rune-kit (D-0093).
//!
//! Each component wraps a rune-kit control with the theme of D-0092 and the Reicon icons of D-0090 fixed, and offers
//! only the sizes and variants that the design uses. The views of the shell call these and never a control of
//! rune-kit. A control whose look still breaks the design gets an implementation of Jade's own behind the same
//! interface, as the group of the sidebar has.

mod button;
mod choice_group;
mod diff_card;
mod icon_button;
mod markdown;
mod prompt_field;
mod search_field;
mod sidebar;
mod sidebar_group;
mod spinner;

pub use button::Button;
pub use choice_group::Choice;
pub use choice_group::ChoiceGroup;
pub use diff_card::DiffCard;
pub use icon_button::IconButton;
pub use markdown::Markdown;
pub use prompt_field::PromptField;
pub use search_field::SearchField;
pub use sidebar::Sidebar;
pub use sidebar_group::SidebarGroup;
pub use spinner::Spinner;
