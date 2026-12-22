# Contributing

Guidelines for both humans and coding agents.

## Principles

PRs that break these won't be accepted.

- **Read-only.** It never writes to, deletes, or signals anything it watches, and never starts, stops or controls agents or processes.
  It only reads transcripts.
  Opening a link the person explicitly picks is the only action it takes.
- **Lightweight.** It uses minimal CPU and memory, reads incrementally, draws the static floor once, re-sends a picture only when it changes, and stays a small dependency set and a single small binary.
- **High performance.** Startup cost grows with recent sessions, not total history.
  Polls read only appended bytes.
  The UI never blocks on I/O, and redraws only changed regions.
  Changes that touch discovery, tailing or rendering include benchmark numbers.
- **Safe.** It never executes anything derived from transcript content.
  The only process it spawns is the OS URL opener, for http/https URLs the person picked, passed as a single argument and never through a shell.
  It handles malformed or hostile input without panicking, and has no unsafe code (add `#![forbid(unsafe_code)]` if it isn't already there).
- **Local and private.** It makes no network calls, sends no telemetry, uses no AI or LLM calls, and shows only tool names and short targets, never file contents or full commands.

## Product

- Keep it simple.
  Prefer one obvious behaviour over options, modes and heuristics.
  - For example, the room comes from the latest tool call instead of a weighted history.
  - Add an option only when the simple behaviour has failed on a real session.
- Show only what is needed.
  A tool call is shown as its tool name and a short target.
  Never show file contents, full paths or full commands.

## Code

[ARCHITECTURE.md](ARCHITECTURE.md) describes how the code fits together.

- The watch thread does all file reading.
  The UI thread never touches the disk.
- The main loop sleeps until one of the wakes in [Main loop](ARCHITECTURE.md#main-loop) arrives.
  Don't add a timer that wakes it more often.
- Time is always an argument, so a test can ask for the exact state at a given time.
  For example, a test can ask exactly where a walking agent is after a given time, with no waiting.
- Behaviour lives in data tables.
  Change behaviour by editing the tables before adding code.
- All art is drawn in code from shaded boxes, with one palette and the light from the upper left.
  Add art the same way.
- Text is fitted with `text::fit`, which cuts at a word boundary and ends with `…`.
  Never clip a label silently.
- `aidlc` is an optional adapter.
  Behaviour without an `aidlc-state.md` must not change.
- Parsing tolerates unknown fields, unknown line types and malformed lines.
  New transcript formats degrade to "no activity", never to an error.

## Development

### Checks

CI runs these, so run them before pushing.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

### Tests

- Tests build synthetic transcripts in code.
- Never copy real transcript content into the repository.

### Snapshots

`--snapshot WxH` prints one frame and exits, and the hidden `--now` flag fixes the clock.
`tests/office.rs` builds a synthetic transcript tree and asserts whole frames, so a layout change shows up as a frame diff.
Check a change at 80x24 and 160x40 before pushing:

```sh
cargo run -- --snapshot 80x24
```

### Commits

- Commits and PR titles follow [Conventional Commits](https://www.conventionalcommits.org).
- [release-please](https://github.com/googleapis/release-please) keeps a release PR open, with the version bump and `CHANGELOG.md` derived from those commits.
  Merging it tags a release.
