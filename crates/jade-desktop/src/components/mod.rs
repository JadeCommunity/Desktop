//! Jade's components: a thin layer over the controls of rune-kit (D-0093).
//!
//! Each component wraps a rune-kit control with the theme of D-0092 and the Reicon icons of D-0090 fixed, and offers
//! only the sizes and variants that the design uses. The views of the shell call these and never a control of
//! rune-kit. A control whose look still breaks the design gets an implementation of Jade's own behind the same
//! interface, as the group of the sidebar has.

mod button;
mod checkbox;
mod choice_group;
mod completion_list;
mod confirmation;
mod diff_card;
mod effort_slider;
mod grouped_select;
mod icon_button;
mod layers;
mod list_row;
mod markdown;
mod menu;
mod modal;
mod option_select;
mod prompt_field;
mod search_field;
mod sidebar;
mod sidebar_group;
mod spinner;
mod split_view;
mod switch;
mod text_field;

pub use button::Button;
pub use checkbox::Checkbox;
pub use choice_group::Choice;
pub use choice_group::ChoiceGroup;
pub use completion_list::Completion;
pub use completion_list::CompletionList;
pub use confirmation::Confirmation;
pub use diff_card::DiffCard;
pub use effort_slider::EffortSlider;
pub use grouped_select::GroupedChoice;
pub use grouped_select::GroupedSelect;
pub use grouped_select::SelectGroup;
pub use icon_button::IconButton;
pub use layers::with_overlays;
pub use list_row::ListRow;
pub use markdown::Markdown;
pub use menu::Menu;
pub use menu::MenuEntry;
pub use modal::Modal;
pub use option_select::OptionSelect;
pub use prompt_field::PromptField;
pub use rune_kit::shell::PaneState;
pub use search_field::SearchField;
pub use sidebar::Sidebar;
pub use sidebar_group::SidebarGroup;
pub use spinner::Spinner;
pub use split_view::SplitView;
pub use split_view::TopRow;
pub use switch::Switch;
pub use text_field::TextField;
