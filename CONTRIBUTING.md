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

### Tests

- Tests build synthetic transcripts in code.
- Never copy real transcript content into the repository.

### Snapshots

- `--snapshot WxH` prints the whole app as text.
  - It includes the ASCII office, the table and the border.
  - `--now` fixes the clock.
- `tests/ascii_office.rs` compares the text with the expected frames.

### Screenshots

- `--snapshot WxH --screenshot PATH` saves the pixel office as a PNG.
  - It leaves out the table and the border, because it can't capture the terminal's font.
- `tests/pixel_office.rs` compares the PNG with `tests/screenshots/<theme>.png`.
  - Every new theme needs a screenshot test.
  - A failed test saves the new screenshot in `target/tmp/screenshots/`.
  - `UPDATE_SCREENSHOTS=1 cargo test --locked` updates the saved screenshots.

### Adding a theme

- Add `src/scene/theme/<name>.rs`, which sets:
  - `name` and `about`, which `--help` shows.
  - `palette`, the colours. Start from `Palette::STANDARD` and change the ones you want.
  - `style`, the floor, walls, windows and rugs. For example, `FloorPattern::Planks` gives a wooden floor.
    - For a new kind of floor or wall, add it to `style.rs` and draw it in `src/scene/room_shell/`.
  - `rooms`, the props in each room, such as bunk beds in a prison.
  - `games`, what agents play in the Idle room, such as basketball.
  - `outfit`, what agents wear, such as orange jumpsuits.
  - `furnishings`, the drinks machines, couches and coffee table.
  - `glows`, small animated lights, such as a torch's flame.
- Reuse props and games from other themes, or draw new ones in `src/scene/theme/<name>/`.
  - Give new props something for agents to do.
- Add the theme to `THEMES` in `src/scene/theme.rs`.
- Save a [screenshot](#screenshots) for its test.

### Benchmark

- For changes to reading transcripts:
  - Run `cargo test --release scan_bench -- --ignored --nocapture`.
  - Put the results in the PR.

### Commits

- Commits and PR titles follow [Conventional Commits](https://www.conventionalcommits.org).
- [release-please](https://github.com/googleapis/release-please) keeps a release PR open.
  The commits decide the version bump, and `CHANGELOG.md` lists the merged PRs, grouped by the type in their title.
  Merging it tags a release.
