# agent-office

[![build](https://github.com/will-molloy/agent-office/actions/workflows/build.yml/badge.svg?branch=main&event=push)](https://github.com/will-molloy/agent-office/actions/workflows/build.yml)
[![codecov](https://codecov.io/gh/will-molloy/agent-office/branch/main/graph/badge.svg)](https://codecov.io/gh/will-molloy/agent-office)

Watch your agents working in a lightweight TUI.

It reads the transcripts coding agents write under `~/.claude/projects` (or `$CLAUDE_CONFIG_DIR/projects`) and shows each session and subagent in an office.
It is read-only and local, so it sends nothing anywhere and never touches a session.

```text
┌ Agent Office ─────────────────────────────────── 5 working · 4 idle · 1 home ┐
│┌ Research · 1 working ──┐┌ Design · 0 working ────┐┌ Dev · 2 working ───────┐│
││ ▄▀▀▄                   ││                        ││ █oo█ Health endpoint   ││
││ █o █ ┌┬┐               ││                        ││ █oo█ web · main        ││
││ ▐██▌▄│││               ││                        ││                        ││
││ Map the sidebar layout ││                        ││                        ││
│┌ Test · 1 working ──────┐┌ Review · 1 working ────┐┌ Idle · 4 ──────────────┐│
││ ▄▀▀▄                   ││ ▄▀▀▄                   ││ █--█ infra · ops-7     ││
││ █--█                   ││ █o █ ▐=▌               ││ █--█ lint · main       ││
││ ▐██▌ z                 ││ ▐██▌▄▐=▌               ││ █--█ notes · main      ││
││ billing · main         ││ Sidebar docs           ││ █^^█ scratch · main    ││
│└────────────────────────┘└────────────────────────┘└────────────────────────┘│
│  Agent                   Room ▼    Model     Last action        Age  Status  │
│  Map the sidebar layout  Research  opus-5.5  Glob **/nav*.md    2s   active  │
│  Health endpoint         Dev       opus-5.5  Edit main.rs       1h   active  │
│  web · main              Dev       opus-5.5  Bash npm run       10s  active  │
│  billing · main          Test      opus-5.5  Bash npm test      1m   idle 6s │
│  Sidebar docs            Review    opus-5.5  Bash gh pr         1h   active  │
│  infra · ops-7           Idle      opus-5.5  AskUserQuestion    4m   idle 4m │
│  lint · main             Idle      opus-5.5                     3m   idle 3m │
│  notes · main            Idle      opus-5.5                     10m  idle 10m│
│  scratch · main          Idle      opus-5.5                     7m   idle 7m │
│  old · main                        opus-5.5                     2h   home 2h │
└ q quit · ? help ─────────────────────────────────────────────────────────────┘
```

## How it works

- Each agent sits in a room for the work its recent tool calls look like: Research, Design, Dev, Test or Review.
  When the session's folder holds an AI-DLC `aidlc-state.md`, its active agent role decides the room first.
- An agent waiting on you (a question, a plan or the end of its turn) moves to the Idle room after `--idle-after`, then goes home after `--home-after`.
- An agent waiting on its own tools, background tasks or subagents stays at its desk.
- Each agent is drawn as a small character made of block and box-drawing characters, so it works in any terminal.
  It reads, sketches, types, tests or reviews at its desk, snoozes while it waits, and sips coffee in the Idle room.
  A room too small for every character lists each agent's face and name instead.
- The table lists every agent: working first, then idle, then home.

More detail in [ARCHITECTURE.md](ARCHITECTURE.md).

## Install

Install from source with Cargo. It needs the [Rust toolchain](https://rustup.rs) 1.88 or later.

```sh
cargo install --git https://github.com/will-molloy/agent-office --locked
```

Or from a clone, `cargo install --path .`.

## Usage

```sh
agent-office                     # watch sessions active in the last 24 hours
agent-office --window 7d         # widen the window
agent-office --snapshot 100x30   # print one frame and exit
agent-office --help              # every option
```

| Key | Action |
| --- | --- |
| `↑` `↓` or `j` `k` | Select an agent |
| `enter` | Show or hide the selected agent's details |
| `s` | Cycle the table sort: room, agent, age, recent |
| `r` | Rescan for transcripts now |
| `?` | Toggle help |
| `esc` | Close a pane |
| `q` | Quit |

Click an agent to select it, and scroll the table with the wheel.
Start with `--no-mouse` to select text with the mouse instead.
`--theme` picks a dark or light palette, and `NO_COLOR` turns colour off.

## License

[GPL-2.0](LICENSE)
