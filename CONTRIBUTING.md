# Contributing

Guidelines for both humans and coding agents.

## Principles

PRs that break these won't be accepted.

- **Read-only.**
  - It never writes to, deletes, or signals anything it watches.
  - It never starts, stops or controls agents or processes.
  - It only reads transcripts.
    Opening a link the person explicitly picks is the only action it takes.
- **Lightweight.**
  - It uses minimal CPU and memory, and reads incrementally.
  - It draws the static floor once, and re-sends a picture only when it changes.
  - It stays a small dependency set and a single small binary.
- **High performance.**
  - Startup cost grows with recent sessions, not total history.
  - Polls read only appended bytes.
  - The UI never blocks on I/O, and redraws only changed regions.
  - Changes that touch discovery, tailing or rendering include benchmark numbers.
- **Safe.**
  - It never executes anything derived from transcript content.
  - The only process it spawns is the OS URL opener, for http/https URLs the person picked, passed as a single argument and never through a shell.
  - It handles malformed or hostile input without panicking.
  - It has no unsafe code (add `#![forbid(unsafe_code)]` if it isn't already there).
- **Local and private.**
  - It makes no network calls, sends no telemetry, and uses no AI or LLM calls.
  - It shows only tool names and short targets, never file contents or full commands.

## Product

- **Keep it simple.**
  - Prefer one obvious behaviour over options, modes and heuristics.
    For example, the room comes from the latest tool call instead of a weighted history.
  - Add an option only when the simple behaviour has failed on a real session.
- **Show only what is needed.**
  - A tool call is shown as its tool name and a short target.
  - Never show file contents, full paths or full commands.

## Code

[ARCHITECTURE.md](ARCHITECTURE.md) describes how the code fits together.

- **Threads.**
  - The watch thread does all file reading, and the UI thread never touches the disk.
  - File system events drive the reads, and polling is only the fallback when events are unavailable.
  - The main loop sleeps until one of the wakes in [Main loop](ARCHITECTURE.md#main-loop) arrives.
    Don't add a timer that wakes it more often.
- **Time is always an argument.**
  - A test can ask for the exact state at a given time.
  - For example, a test can ask exactly where a walking agent is after a given time, with no waiting.
- **Behaviour lives in data tables.**
  - Change behaviour by editing the tables before adding code.
- **Art.**
  - All art is drawn in code from shaded boxes, with one palette and the light from the upper left.
  - Add art the same way.
  - Keep per-frame work to the agents, since the rooms are cached.
  - With Kitty, move sprite placements instead of sending pixels.
  - Draw nothing while nothing changes.
- **Text.**
  - Text is fitted with `text::fit`, which cuts at a word boundary and ends with `…`.
  - Never clip a label silently.
- **Input.**
  - Parsing tolerates unknown fields, unknown line types and malformed lines.
  - New transcript formats degrade to "no activity", never to an error.
  - `aidlc` is an optional adapter, and behaviour without an `aidlc-state.md` must not change.
- **Actions.**
  - `open_url` is the only code that acts outside the app.
  - It hands an `http` or `https` link the person picked to the OS opener as a single argument, never through a shell.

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

### Benchmark

Changes to discovery or tailing include benchmark numbers.
`scan_bench` times the watch on 100 recent and 5,000 older synthetic transcripts.

```sh
cargo test --release scan_bench -- --ignored --nocapture
```

### Commits

- Commits and PR titles follow [Conventional Commits](https://www.conventionalcommits.org).
- [release-please](https://github.com/googleapis/release-please) keeps a release PR open.
  The commits decide the version bump, and `CHANGELOG.md` lists the merged PRs, grouped by the type in their title.
  Merging it tags a release.
