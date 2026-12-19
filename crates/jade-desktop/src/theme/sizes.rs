/// Fixed sizes of the shell in points: widths of regions, controls and the marks drawn on a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
	/// The width of the sidebar when it opens for the first time, and when the person double-clicks its edge (D-0091).
	pub sidebar_width: f32,

	/// The narrowest the person can drag the sidebar to. Dragging it below half of this hides it.
	pub sidebar_minimum_width: f32,

	/// The widest the person can drag the sidebar to. The smallest window still leaves the main panel 312 points.
	pub sidebar_maximum_width: f32,

	/// The widest a message in the middle of an empty area gets.
	pub message_width: f32,

	/// The widest a panel in the middle of the main area gets, such as the one that starts a session.
	pub panel_width: f32,

	/// The height of the sidebar's first row and of the top row of the main panel, in whose middle the traffic lights
	/// sit. rune-kit's toolbar, which draws the top row, has this height.
	pub header_height: f32,

	/// The window's background around the main panel, where the sidebar does not border it (D-0100).
	pub frame_inset: f32,

	/// How far the traffic lights sit above the middle of the top row of the main panel, with the profile and the button
	/// that hides the sidebar on their line (D-0109).
	pub window_buttons_lift: f32,

	/// The widest the transcript of a session and its composer get, centred in the main area.
	pub transcript_width: f32,

	/// The widest the bubble of a prompt gets.
	pub prompt_width: f32,

	/// The width of the list of slash commands over the composer.
	pub completion_width: f32,

	/// The narrowest a menu gets.
	pub menu_width: f32,

	/// The height of a field or a button in the sidebar, and the side of a square icon button.
	pub control_height: f32,

	/// The smallest side of a target that a pointer presses: 24 points, as WCAG 2.2 asks at level AA (2.5.8).
	pub minimum_target: f32,

	/// The height of a session row: three lines of text and the padding around them. Every row shares it.
	pub session_row_height: f32,

	/// The side of an icon on a line of text in the session view, such as the marks of the plan and of a question.
	pub row_icon: f32,

	/// The side of the marks of a session row (D-0100): the letter of the project, the host, the agent and the mark that
	/// a session waits for the person. They sit in the middle of a line of meta text, a point clear of its top and
	/// bottom.
	pub row_mark: f32,

	/// The dot that says how the application stands with the host.
	pub status_mark: f32,

	/// The spinner of a session whose turn is running.
	pub spinner: f32,

	/// The line that divides two regions of the window.
	pub divider: f32,

	/// The width of a window over the shell in two columns, such as the settings (D-0107).
	pub modal_width: f32,

	/// The height of that window, which stays the same from one of its pages to the next. A smaller window clamps it.
	pub modal_height: f32,

	/// The width of the left column of that window, which lists its pages.
	pub modal_navigation_width: f32,

	/// The widest the list of a select with groups gets, such as the models of a new session. A longer line wraps.
	pub grouped_select_width: f32,

	/// The width of the track of the effort slider.
	pub effort_track_width: f32,

	/// The height of the track of the effort slider and of its handle: the smallest target of WCAG 2.2 at level AA.
	pub effort_track_height: f32,

	/// The width of the handle of the effort slider.
	pub effort_handle_width: f32,

	/// The side of a square of the glow of the effort slider's last stop.
	pub effort_particle: f32,
}

impl Sizes {
	pub(super) const fn standard() -> Self {
		return Self {
			sidebar_width: 260.0,
			sidebar_minimum_width: 220.0,
			sidebar_maximum_width: 400.0,
			message_width: 360.0,
			panel_width: 440.0,
			header_height: 48.0,
			frame_inset: 8.0,
			window_buttons_lift: 6.0,
			transcript_width: 720.0,
			prompt_width: 520.0,
			completion_width: 360.0,
			menu_width: 200.0,
			control_height: 28.0,
			minimum_target: 24.0,
			session_row_height: 68.0,
			row_icon: 16.0,
			row_mark: 14.0,
			status_mark: 8.0,
			spinner: 12.0,
			divider: 1.0,
			modal_width: 760.0,
			modal_height: 520.0,
			modal_navigation_width: 200.0,
			grouped_select_width: 360.0,
			effort_track_width: 240.0,
			effort_track_height: 24.0,
			effort_handle_width: 12.0,
			effort_particle: 3.0,
		};
	}
}
