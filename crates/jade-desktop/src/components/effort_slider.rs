use std::rc::Rc;

use rune::Color;
use rune::Drag;
use rune::El;
use rune::HasPopup;
use rune::LoopSpec;
use rune::Phase;
use rune::Shadow;
use rune::Tx;
use rune::el;
use rune::row;
use rune::text;
use rune_kit::Placement;
use rune_kit::Popover;
use rune_kit::Select;

use crate::theme::ColorTokens;
use crate::theme::Dark;
use crate::theme::Theme;
use crate::theme::dark;

/// Gives the popover its handler for closing.
type Close = Box<dyn FnOnce(Popover) -> Popover>;

/// Opens or closes the popover.
type Toggle<S> = Box<dyn Fn(&mut S)>;

/// Moves the handle to a stop.
type Choose<S> = Rc<dyn Fn(&mut S, usize)>;

/// The width of the ring around the focused track, and its distance from the track, as rune-kit's controls draw theirs.
const FOCUS_RING: f32 = 2.0;

/// What the two ends of the track say.
const FASTER: &str = "Faster";
const SMARTER: &str = "Smarter";

/// How far the squares of the glow of the last stop reach from the handle, in widths of the handle.
const GLOW_REACH: [f32; 3] = [1.0, 1.5, 2.0];

/// The directions of the squares around the handle of the last stop, in turns from the right.
const GLOW_DIRECTIONS: [f32; 8] = [0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875];

/// A setting of a few levels in order, from faster to smarter, such as the effort of a model.
///
/// The name of its level shows in quiet text, which opens a popover with a track of one stop per level, filled up to a
/// handle. The arrow keys move the handle a stop, a press or a drag puts it on the nearest stop, and Escape closes the
/// popover.
///
/// The last stop, the most the model can do, glows: the fill turns into squares of the accent that twinkle, and squares
/// scatter around the handle. They hold still when the system asks for less motion.
pub struct EffortSlider<'stops, S> {
	key: String,
	label: String,
	stops: &'stops [&'stops str],
	current: usize,
	open: bool,
	toggle: Option<Toggle<S>>,
	close: Option<Close>,
	choose: Option<Choose<S>>,
}

impl<'stops, S> EffortSlider<'stops, S>
where
	S: 'static,
{
	/// A slider keyed `key`, which a screen reader calls `label`, over the names of `stops`, at `current`.
	#[must_use]
	pub fn new(key: impl Into<String>, label: impl Into<String>, stops: &'stops [&'stops str], current: usize) -> Self {
		return Self {
			key: key.into(),
			label: label.into(),
			stops,
			current: current.min(stops.len().saturating_sub(1)),
			open: false,
			toggle: None,
			close: None,
			choose: None,
		};
	}

	/// Whether the popover shows.
	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// Called when the person presses the name of the level, to open or close the popover.
	#[must_use]
	pub fn on_toggle(mut self, toggle: impl Fn(&mut S) + 'static) -> Self {
		self.toggle = Some(Box::new(toggle));

		return self;
	}

	/// Called when the popover closes, on Escape or a press outside it.
	#[must_use]
	pub fn on_close(mut self, close: impl Fn(&mut S) + Clone + 'static) -> Self {
		self.close = Some(Box::new(move |popover: Popover| return popover.on_close(close)));

		return self;
	}

	/// Called with the stop that the person moves the handle to.
	#[must_use]
	pub fn on_choose(mut self, choose: impl Fn(&mut S, usize) + 'static) -> Self {
		self.choose = Some(Rc::new(choose));

		return self;
	}

	/// The name of the level, and the popover in `layer` while it is open.
	#[must_use]
	pub fn build(mut self, layer: &mut Vec<El>) -> El {
		let Dark { theme, kit } = dark();
		let name = self.stops.get(self.current).copied().unwrap_or_default();
		let names = [name];
		let mut select = Select::new(self.key.as_str(), &names)
			.label(self.label.as_str())
			.current(Some(name))
			.open(self.open);

		if let Some(toggle) = self.toggle.take() {
			let opening = !self.open;
			let track = [self.key.as_str(), "-track"].concat();

			select = select.on_toggle_tx(move |state: &mut S, transaction: &mut Tx| {
				toggle(state);

				// The arrow keys move the handle as soon as the popover shows.
				if opening {
					transaction.focus_when_shown(track.as_str(), false);
				}
			});
		}

		let trigger = select.trigger(kit).has_popup(HasPopup::Dialog);

		if !self.open {
			return trigger;
		}

		let colors = &theme.colors;
		let top = self.current + 1 == self.stops.len() && self.current > 0;

		let heading = row()
			.gap(theme.spacing.small)
			.child(
				text(self.label.as_str())
					.font(theme.typography.body)
					.color(colors.text_secondary),
			)
			.child(
				text(name)
					.key([self.key.as_str(), "-name"].concat())
					.font(theme.typography.body)
					.color(name_color(colors, top)),
			);

		let ends = row()
			.w_full()
			.child(text(FASTER).font(theme.typography.caption).color(colors.text_tertiary))
			.child(el().grow(1.0))
			.child(text(SMARTER).font(theme.typography.caption).color(colors.text_tertiary));

		let content = rune::col().gap(theme.spacing.medium).child(heading).child(
			rune::col()
				.gap(theme.spacing.small)
				.child(ends)
				.child(self.track(theme, name, top)),
		);

		let mut popover = Popover::new([self.key.as_str(), "-popover"].concat())
			.anchor_key([self.key.as_str(), "-trigger"].concat())
			.label(self.label.as_str())
			.placement(Placement::TopEnd)
			.padding(theme.spacing.large)
			.close_on_escape(true)
			.open(true)
			.child(content);

		if let Some(close) = self.close.take() {
			popover = close(popover);
		}

		popover.build_overlay(kit, layer);

		return trigger;
	}

	/// The track: a dot for each stop, filled up to the handle, which a screen reader reads as a slider.
	fn track(&self, theme: &Theme, name: &str, top: bool) -> El {
		let colors = &theme.colors;
		let sizes = &theme.sizes;
		let width = sizes.effort_track_width;
		let height = sizes.effort_track_height;
		let handle_width = sizes.effort_handle_width;
		let dot = theme.spacing.extra_small;
		let count = self.stops.len();
		let cell = width / points(count);
		let center = move |stop: usize| return cell * (points(stop) + 0.5);
		let last = count.saturating_sub(1);
		let current = self.current;
		let fill_width = center(current) + handle_width / 2.0;

		let mut track = el()
			.key([self.key.as_str(), "-track"].concat())
			.w(width)
			.h(height)
			.radius(theme.radii.small)
			.fill(colors.background_raised)
			.focus_ring(FOCUS_RING, FOCUS_RING, colors.focus_ring)
			.label(self.label.as_str())
			.range_value(
				f64::from(u16::try_from(current).unwrap_or(u16::MAX)),
				0.0,
				f64::from(u16::try_from(last).unwrap_or(u16::MAX)),
			)
			.a11y_value(name);

		let fill = el()
			.absolute(0.0, 0.0)
			.size(fill_width, height)
			.radius(theme.radii.small)
			.fill(colors.accent.alpha(fill_alpha(top)))
			.a11y_hidden();

		track = track.child(fill);

		if top {
			track = track.children(twinkling_fill(theme, fill_width - handle_width));
		}

		for stop in (0..count).filter(|stop| return *stop != current) {
			track = track.child(
				el().key([self.key.as_str(), "-stop-", &stop.to_string()].concat())
					.absolute(center(stop) - dot / 2.0, (height - dot) / 2.0)
					.size(dot, dot)
					.radius(dot / 2.0)
					.fill(dot_ink(colors, stop < current))
					.a11y_hidden(),
			);
		}

		let mut handle = el()
			.key([self.key.as_str(), "-handle"].concat())
			.absolute(center(current) - handle_width / 2.0, 0.0)
			.size(handle_width, height)
			.radius(theme.radii.small)
			.fill(colors.accent)
			.a11y_hidden();

		if top {
			handle = handle
				.box_shadow(Shadow {
					blur: handle_width * 1.5,
					spread: 2.0,
					color: colors.accent.alpha(0.75),
					..Shadow::default()
				})
				.children(scattered_glow(theme));
		}

		track = track.child(handle);

		let Some(choose) = self.choose.clone() else {
			return track;
		};

		let stepping = Rc::clone(&choose);

		return track
			.on_step(move |state: &mut S, delta: i32, _: &mut Tx| {
				let moved = isize::try_from(delta).map_or(current, |delta| return current.saturating_add_signed(delta));

				stepping(state, moved.min(last));
			})
			.on_drag(move |state: &mut S, drag: &mut Drag, _: &mut Tx| {
				if drag.phase == Phase::Up {
					return;
				}

				let nearest = (0..count).min_by(|first, second| {
					return (center(*first) - drag.x).abs().total_cmp(&(center(*second) - drag.x).abs());
				});

				if let Some(nearest) = nearest {
					choose(state, nearest);
				}
			});
	}
}

/// Squares of the accent over the fill of the last stop, sparse and dim at the left and dense and bright at the
/// handle, each twinkling at its own pace.
fn twinkling_fill(theme: &Theme, width: f32) -> Vec<El> {
	let side = theme.sizes.effort_particle;
	let pitch = side + theme.sizes.divider;
	let height = theme.sizes.effort_track_height;
	let first_top = (height - pitch.mul_add(3.0, side)) / 2.0;
	let rows = (0_u16..)
		.map(|row| return (row, pitch.mul_add(f32::from(row), first_top)))
		.take_while(|(_, top)| return top + side <= height);

	let mut squares = Vec::new();

	for (row, top) in rows {
		let columns = (0_u16..)
			.map(|column| return (column, pitch.mul_add(f32::from(column), side)))
			.take_while(|(_, left)| return left + side <= width);

		for (column, left) in columns {
			let seed = u32::from(row) * 131 + u32::from(column);
			let along = left / width;

			if noise(seed) >= along.mul_add(0.75, 0.25) {
				continue;
			}

			let brightness = (0.7 * along.sqrt()).mul_add(0.6_f32.mul_add(noise(seed ^ 0x9e37), 0.4), 0.3);
			let color = theme.colors.accent.mix(theme.colors.text_primary, noise(seed ^ 0x51ed) * 0.5);

			squares.push(
				el().absolute(left, top)
					.size(side, side)
					.fill(color)
					.opacity(brightness)
					.looping(LoopSpec::opacity(
						f64::from(noise(seed ^ 0x2545).mul_add(1.6, 1.2)),
						f64::from(noise(seed ^ 0x68e3)),
						0.55,
						1.0,
					))
					.a11y_hidden(),
			);
		}
	}

	return squares;
}

/// Squares of the accent scattered around the handle of the last stop, which twinkle.
fn scattered_glow(theme: &Theme) -> Vec<El> {
	let side = theme.sizes.effort_particle;
	let handle_width = theme.sizes.effort_handle_width;
	let center = (handle_width / 2.0, theme.sizes.effort_track_height / 2.0);
	let mut squares = Vec::new();

	for (direction_index, turn) in (0_u32..).zip(GLOW_DIRECTIONS) {
		for (reach_index, reach) in (0_u32..).zip(GLOW_REACH) {
			let seed = direction_index * 7 + reach_index;

			if noise(seed ^ 0x3c6e) < 0.35 {
				continue;
			}

			let angle = turn * std::f32::consts::TAU;
			let distance = handle_width * reach;
			let left = angle.cos().mul_add(distance, center.0) - side / 2.0;
			let top = angle.sin().mul_add(-distance, center.1) - side / 2.0;

			squares.push(
				el().absolute(left, top)
					.size(side, side)
					.fill(theme.colors.accent)
					.opacity(1.1 - reach / 3.0)
					.looping(LoopSpec::opacity(
						f64::from(noise(seed ^ 0x7f4a).mul_add(1.2, 0.9)),
						f64::from(noise(seed ^ 0x1b87)),
						0.5,
						1.0,
					))
					.a11y_hidden(),
			);
		}
	}

	return squares;
}

/// The colour of the name of the level: the accent at the last stop, as the glow of the track.
const fn name_color(colors: &ColorTokens, top: bool) -> Color {
	if top {
		return colors.accent;
	}

	return colors.text_primary;
}

/// How much of the accent the fill takes: little at the last stop, where its squares carry the colour.
const fn fill_alpha(top: bool) -> f32 {
	if top {
		return 0.12;
	}

	return 0.32;
}

/// The colour of the dot of a stop, on the fill or past the handle.
fn dot_ink(colors: &ColorTokens, filled: bool) -> Color {
	if filled {
		return colors.text_primary.alpha(0.6);
	}

	return colors.text_tertiary;
}

/// A number from 0 to 1 that `seed` always gives, so that the squares of the glow sit in the same places on every
/// frame and in every snapshot.
fn noise(seed: u32) -> f32 {
	let mut hash = seed.wrapping_mul(0x9e37_79b9);

	hash ^= hash >> 15;
	hash = hash.wrapping_mul(0x85eb_ca6b);
	hash ^= hash >> 13;

	let high = u16::try_from(hash >> 16).unwrap_or(u16::MAX);

	return f32::from(high) / f32::from(u16::MAX);
}

/// A count of stops as a number of points.
fn points(count: usize) -> f32 {
	return f32::from(u16::try_from(count).unwrap_or(u16::MAX));
}
