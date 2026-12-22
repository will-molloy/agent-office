# Contributing

Guidelines for both humans and coding agents.

## Principles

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
- **High quality.**
  - The bar for quality is as high as the bar for performance and weight.
  - What the office shows looks right and behaves believably.
    For example, table tennis and pool play like the real games, with serves, rallies, misses and agents walking to their shots.
  - Rendering is pixel-polished, with nothing clipping or overlapping wrongly and nothing teleporting.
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

## Development

Also see [ARCHITECTURE.md](ARCHITECTURE.md).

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

### Room renders

`render_rooms` draws every room with the real drawing code at several tiers, panel sizes, zooms and one pan, with fixed agents and clock.
It writes one PNG per picture and a labelled `contact-sheet.png`.
Review a visual change by rendering before and after, and comparing the two folders.
A change meant to leave the pictures alone must leave them byte-identical.
`--theme <name>` renders one theme, `classic` unless named, and `--theme all` renders each theme into a folder of its own.
Check a visual change in every theme.
`--holiday <name>` dresses the rooms for one holiday, `--holiday all` renders each holiday into a folder of its own, and `--beat <n>` shows the animated parts on that beat.
The render tool draws no holiday unless named, so its pictures match the undecorated office.

```sh
cargo run --release --example render_rooms -- <out dir> [--theme <name>|all] [--holiday <name>|auto|none|all] [--beat <n>]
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
