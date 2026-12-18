#!/usr/bin/env bash
# Launches, inspects and tears down isolated jade-desktop windows for verification.
# Run it with no argument for the list of commands. See ../SKILL.md.
set -euo pipefail

script_directory=$(cd "$(dirname "$0")" && pwd)
checkout=$(git -C "$script_directory" rev-parse --show-toplevel)
rune_program="$checkout/.devenv/state/rune-cli/bin/rune"
desktop_program="$checkout/target/debug/jade-desktop"
jade_program="$checkout/target/debug/jade"
evidence_root="$checkout/target/verification"

usage() {
	cat <<'EOF'
Usage: verify.sh <command> [arguments]

  build                      Build rune, the default plugins, jade and jade-desktop (runs devenv; minutes).
  launch [--failing-host]    Start an isolated window and print the run name. --failing-host puts a jade
                             that exits at once beside a copy of the application.
  doctor <run>               Read-only check that the run's window and host are worth driving.
  inspect <run> <arguments>  rune inspect on the run's window, such as: inspect <run> tree --compact
  status <run>               jade status for the run's host.
  capture <run> <name>       Save a screenshot, the tree and jade status into the run's evidence folder.
  stop-host <run>            End the run's host, as if it crashed.
  start-host <run>           Start a host for the run's state directory again.
  cleanup <run>              Close the window, end the host, remove the scratch files. Keeps the evidence.
EOF
}

fail() {
	echo "verify.sh: $*" >&2
	exit 1
}

run_directory() {
	echo "/tmp/jade-verify-$1"
}

# Loads the variables that launch wrote for a run.
load_run() {
	[ $# -ge 1 ] || fail "name the run, as launch printed it"
	run=$1
	directory=$(run_directory "$run")
	# run.env sets these. They start empty so that a missing line shows as an empty value.
	state_directory='' inspect_socket='' evidence='' failing_host='' desktop_pid=''
	[ -f "$directory/run.env" ] || fail "no run named $run in $directory"
	# shellcheck source=/dev/null
	. "$directory/run.env"
}

rune_inspect() {
	"$rune_program" inspect --socket "$inspect_socket" "$@"
}

host_pids() {
	pgrep -f "serve --state-directory $state_directory\$" || true
}

pinned_rune_revision() {
	sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' "$checkout/Cargo.toml"
}

connection_label() {
	rune_inspect tree --compact 2>/dev/null | grep -o '"key":"connection","name":"[^"]*"' | sed 's/.*"name":"\([^"]*\)"/\1/' || true
}

# Waits until the connection status reads the label, up to the timeout in seconds.
wait_for_connection() {
	local label=$1 timeout=$2 waited=0

	while [ "$(connection_label)" != "$label" ]; do
		[ "$waited" -lt "$((timeout * 2))" ] || fail "the connection status reads '$(connection_label)', not '$label', after $timeout seconds"
		sleep 0.5
		waited=$((waited + 1))
	done
}

command_build() {
	cd "$checkout"
	devenv tasks run desktop:rune-cli
	devenv tasks run desktop:plugins
	devenv shell -- cargo gc build -p jade -p jade-desktop
}

command_launch() {
	local failing_host=false

	if [ "${1:-}" = "--failing-host" ]; then
		failing_host=true
	fi

	[ -x "$desktop_program" ] && [ -x "$jade_program" ] || fail "no build in $checkout/target/debug: run verify.sh build"
	[ -x "$rune_program" ] || fail "no rune command: run verify.sh build"

	run="$(date +%Y%m%d-%H%M%S)-$$"
	directory=$(run_directory "$run")
	mkdir -p "$directory/state" "$directory/configuration" "$evidence_root/$run"

	local program=$desktop_program

	# The application starts the jade that sits beside its executable, so a failing host needs a copy of the
	# application next to a jade that exits at once. Cleanup removes both.
	if [ "$failing_host" = true ]; then
		mkdir -p "$directory/application"
		cp "$desktop_program" "$directory/application/jade-desktop"
		printf '#!/bin/sh\necho "verification: this host refuses to start" >&2\nexit 3\n' > "$directory/application/jade"
		chmod +x "$directory/application/jade"
		program="$directory/application/jade-desktop"
	fi

	cat > "$directory/run.env" <<EOF
run=$run
directory=$directory
state_directory=$directory/state/jade
inspect_socket=$directory/inspect.sock
evidence=$evidence_root/$run
failing_host=$failing_host
EOF
	# shellcheck source=/dev/null
	. "$directory/run.env"

	XDG_STATE_HOME="$directory/state" XDG_CONFIG_HOME="$directory/configuration" RUNE_INSPECT_SOCKET="$inspect_socket" \
		nohup "$program" > "$directory/desktop.log" 2>&1 &
	echo "desktop_pid=$!" >> "$directory/run.env"

	local waited=0
	until rune_inspect hello --compact > /dev/null 2>&1; do
		[ "$waited" -lt 120 ] || fail "the window did not open its inspect socket in 60 seconds; see $directory/desktop.log"
		sleep 0.5
		waited=$((waited + 1))
	done

	if [ "$failing_host" = true ]; then
		wait_for_connection "Host did not start" 30
	else
		wait_for_connection "Connected" 60
	fi

	echo "$run"
}

window_runs() { kill -0 "$desktop_pid" 2>/dev/null; }
socket_answers() { rune_inspect hello --compact > /dev/null 2>&1; }
built_at_pin() { rune_inspect hello --compact 2>/dev/null | grep -q "\"runeRev\":\"$(pinned_rune_revision)\""; }
build_is_current() { [ -z "$(find "$checkout/crates" -name '*.rs' -newer "$desktop_program" -print -quit)" ]; }
no_host_runs() { [ -z "$(host_pids)" ]; }
one_host_runs() { [ "$(host_pids | wc -l | tr -d ' ')" = 1 ]; }
host_answers() { "$jade_program" status --state-directory "$state_directory" > /dev/null 2>&1; }
connection_reads() { [ "$(connection_label)" = "$1" ]; }

command_doctor() {
	load_run "$@"
	local problems=0

	check() {
		local label=$1
		shift

		if "$@"; then
			echo "ok    $label"
		else
			echo "FAIL  $label"
			problems=$((problems + 1))
		fi
	}

	check "window process $desktop_pid runs" window_runs
	check "inspect socket $inspect_socket answers" socket_answers
	check "window built at the Rune pin $(pinned_rune_revision | cut -c1-12)" built_at_pin
	check "build is newer than every source file of crates/" build_is_current

	if [ "$failing_host" = true ]; then
		check "no host runs for $state_directory" no_host_runs
		check "window shows Host did not start" connection_reads "Host did not start"
	else
		check "one host runs for $state_directory" one_host_runs
		check "jade status answers on $state_directory" host_answers
		echo "      connection status reads: $(connection_label)"
	fi

	[ "$problems" -eq 0 ] || fail "$problems check(s) failed"
}

command_inspect() {
	load_run "$1"
	shift
	rune_inspect "$@"
}

command_status() {
	load_run "$@"
	"$jade_program" status --state-directory "$state_directory"
}

command_capture() {
	load_run "$1"
	[ $# -ge 2 ] || fail "name the capture, such as: capture <run> connected"
	local name=$2 index

	mkdir -p "$evidence"
	index=$(printf '%02d' "$(find "$evidence" -name '*.png' | wc -l | tr -d ' ')")

	rune_inspect snap "$evidence/$index-$name.png" --compact > /dev/null
	rune_inspect tree > "$evidence/$index-$name.tree.json"
	{
		echo "\$ jade status --state-directory $state_directory"
		"$jade_program" status --state-directory "$state_directory" 2>&1 && echo "exit 0" || echo "exit $?"
	} > "$evidence/$index-$name.status.txt"

	echo "$evidence/$index-$name.png"
}

command_stop_host() {
	load_run "$@"
	local pids
	pids=$(host_pids)
	[ -n "$pids" ] || fail "no host runs for $state_directory"

	# shellcheck disable=SC2086 # One pid per word.
	kill $pids
	while [ -n "$(host_pids)" ]; do sleep 0.2; done
	echo "ended host $pids"
}

command_start_host() {
	load_run "$@"
	[ -z "$(host_pids)" ] || fail "a host already runs for $state_directory"

	nohup "$jade_program" serve --state-directory "$state_directory" >> "$directory/started-host.log" 2>&1 &
	echo "started host $!"
}

command_cleanup() {
	load_run "$@"

	mkdir -p "$evidence/logs"
	cp "$directory/desktop.log" "$evidence/logs/" 2>/dev/null || true
	cp "$directory/started-host.log" "$evidence/logs/" 2>/dev/null || true
	cp "$state_directory/logs/host.log" "$evidence/logs/" 2>/dev/null || true

	if kill -0 "$desktop_pid" 2>/dev/null; then
		rune_inspect call quit '{"confirm": true}' --compact > /dev/null 2>&1 || true

		local waited=0
		while kill -0 "$desktop_pid" 2>/dev/null && [ "$waited" -lt 20 ]; do
			sleep 0.5
			waited=$((waited + 1))
		done

		if kill -0 "$desktop_pid" 2>/dev/null; then
			kill "$desktop_pid"
		fi
	fi

	local pids
	pids=$(host_pids)
	if [ -n "$pids" ]; then
		# shellcheck disable=SC2086 # One pid per word.
		kill $pids
	fi

	rm -rf "$directory"
	echo "cleaned $run; evidence kept in $evidence"
}

command=${1:-}
[ $# -eq 0 ] || shift

case "$command" in
	build) command_build ;;
	launch) command_launch "$@" ;;
	doctor) command_doctor "$@" ;;
	inspect) command_inspect "$@" ;;
	status) command_status "$@" ;;
	capture) command_capture "$@" ;;
	stop-host) command_stop_host "$@" ;;
	start-host) command_start_host "$@" ;;
	cleanup) command_cleanup "$@" ;;
	*) usage; [ -n "$command" ] && exit 1; exit 0 ;;
esac
