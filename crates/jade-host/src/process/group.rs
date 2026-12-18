use rustix::process::Pid;
use rustix::process::Signal;
use rustix::process::kill_process_group;
use tokio::process::Child;

/// The process group of a program that the host started. Dropping it kills
/// every process in the group, unless [`release`](Self::release) was called.
///
/// The group's identifier is the program's process identifier, because the
/// host starts the program with `process_group(0)`. Once the program is gone,
/// the identifier stays reserved while a process of the group lives, which is
/// the case the kill is for.
#[derive(Debug)]
pub struct Group {
	leader: Option<Pid>,
}

impl Group {
	/// The group that `child` leads. It holds nothing for a child that
	/// was waited for already.
	#[must_use]
	pub fn of(child: &Child) -> Self {
		let leader = child
			.id()
			.and_then(|identifier| return i32::try_from(identifier).ok())
			.and_then(Pid::from_raw);

		return Self { leader };
	}

	/// Keeps the processes of the group alive when this value is dropped.
	pub const fn release(&mut self) {
		self.leader = None;
	}

	/// Asks every process of the group to end, with `SIGTERM`. The group is
	/// still killed when this value is dropped.
	pub fn terminate(&self) {
		self.signal(Signal::TERM);
	}

	/// Kills every process of the group now.
	pub fn kill(&self) {
		self.signal(Signal::KILL);
	}

	fn signal(&self, signal: Signal) {
		let Some(leader) = self.leader else {
			return;
		};

		// The group may be empty already, which is what the caller wants.
		let _ = kill_process_group(leader, signal);
	}
}

impl Drop for Group {
	fn drop(&mut self) {
		self.kill();
	}
}
