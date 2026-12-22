# agent-office

[![build](https://github.com/will-molloy/agent-office/actions/workflows/build.yml/badge.svg?branch=main&event=push)](https://github.com/will-molloy/agent-office/actions/workflows/build.yml)
[![codecov](https://codecov.io/gh/will-molloy/agent-office/branch/main/graph/badge.svg)](https://codecov.io/gh/will-molloy/agent-office)

Watch your agents working in a lightweight TUI.

![The pixel office, with agents working in five rooms and playing games in the Idle room, above the agent table](docs/office.png)

*Agents read, sketch, type, test or review at their desks, snooze while they wait, and take a break in the Idle room.*

## How it works

1. agent-office reads the transcripts your agents write under `~/.claude/projects` (or `$CLAUDE_CONFIG_DIR/projects`), one for each session and subagent.
   - **It is read-only and local, so it sends nothing anywhere and never touches a session.**
2. It puts each agent in a room from its recent tool calls: Research, Design, Dev, Test or Review.
3. It draws the office, with each agent as a character in its room, and a table of every agent, with the ones that need your attention first.
   - In a terminal with the Kitty graphics protocol, such as Kitty or Ghostty, each room is drawn as pixel art, with a fallback to Sixel or iTerm2 graphics, such as in Windows Terminal, Konsole or WezTerm.
   - Elsewhere, or with `--art ascii`, each agent is drawn as a small character made of block and box-drawing characters, so it works in any terminal.
     ```text
     ┌ Agent Office ──────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
     │┌ Research · 1 working ──┐┌ Design · 0 working ────┐┌ Dev · 2 working ───────┐│
     ││ ▄▀▀▄                   ││                        ││ █oo█ Health endpoint   ││
     ││ █o █ ┌┬┐               ││                        ││ █oo█ web · main        ││
     ││ ▐██▌▄│││               ││                        ││                        ││
     ││ Map the sidebar layout ││                        ││                        ││
     │┌ Test · 1 working ──────┐┌ Review · 1 working ────┐┌ Idle · 4 ──────────────┐│
     ││ ▄▀▀▄                   ││ ▄▀▀▄                   ││ █--█ lint · main       ││
     ││ █--█                   ││ █o █ ▐=▌               ││ █--█ infra · ops-7     ││
     ││ ▐██▌ z                 ││ ▐██▌▄▐=▌               ││ █--█ notes · main      ││
     ││ billing · main         ││ Sidebar docs           ││ █^^█ scratch · main    ││
     │└────────────────────────┘└────────────────────────┘└────────────────────────┘│
     │  Agent             Room ▼    Ticket   PR      Last action       Age  Status  │
     │! lint · main       Idle               GH #12  GH #12 ready…     3m   PR ready│
     │! infra · ops-7     Idle      OPS-7            Which cache…      4m   question│
     │! notes · main      Idle                       Done.             10m  reply   │
     │  Map the sidebar…  Research                   Glob **/nav*.md   2s   active  │
     │  Health endpoint   Dev       ABC-123          Edit main.rs      1h   active  │
     │  web · main        Dev                        Bash npm run      8s   active  │
     │  billing · main    Test                       Bash npm test     1m   idle 6s │
     │  Sidebar docs      Review             GH #7   Bash gh pr        1h   active  │
     │  scratch · main    Idle                                         7m   idle 7m │
     │  old · main                                                     2h   home 2h │
     └ q quit ──────────────────────────────────────────────────────────────────────┘
     ```

More detail in [ARCHITECTURE.md](ARCHITECTURE.md).

## Install

Install from source with Cargo. It needs the [Rust toolchain](https://rustup.rs) 1.88 or later.

```sh
cargo install --git https://github.com/will-molloy/agent-office --locked
```

Or from a clone:

```sh
cargo install --path .
```

## Usage

```sh
agent-office
```

Options (optional):

- `--help` - list every option
- `--art auto|pixel|ascii` - how to draw the office
- `--theme auto|dark|light` - the colour palette
- `--office-theme <name>` - the look of the pixel office, such as `carpet`, and `classic` by default. `--help` lists every look
- `--holiday auto|none|<name>` - dress the pixel office for a holiday. `auto` is the default and follows the local date, even while the office stays open. `none` turns it off, and a name forces that holiday on any date. `--help` lists every holiday
- `--window <duration>` - how far back to show sessions, such as `7d`
- `--ticket-url <template>` - where ticket keys link, such as `https://tracker.example.com/browse/{key}`
- `--bell` - ring the bell when an agent needs you
- `--no-mouse` - let the terminal select text

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[GPL-2.0](LICENSE)
