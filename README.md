# agent-office

[![build](https://github.com/will-molloy/agent-office/actions/workflows/build.yml/badge.svg?branch=main&event=push)](https://github.com/will-molloy/agent-office/actions/workflows/build.yml)
[![codecov](https://codecov.io/gh/will-molloy/agent-office/branch/main/graph/badge.svg)](https://codecov.io/gh/will-molloy/agent-office)

Watch your agents working in a lightweight TUI.

It reads the transcripts coding agents write under `~/.claude/projects` (or `$CLAUDE_CONFIG_DIR/projects`) and shows each session and subagent in an office.
It is read-only and local, so it sends nothing anywhere and never touches a session.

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
└ q quit · ? help ─────────────────────────────────────────────────────────────┘
```

## How it works

1. agent-office reads the transcripts your agents write as they work.
2. It puts each agent in a room from its recent tool calls: Research, Design, Dev, Test or Review.
3. It draws the office, with each agent as a character in its room, and a table of every agent, with the ones that need your attention first.
   - Each agent is drawn as a small character made of block and box-drawing characters, so it works in any terminal.
     It reads, sketches, types, tests or reviews at its desk, snoozes while it waits, and sips coffee in the Idle room.

More detail in [ARCHITECTURE.md](ARCHITECTURE.md).

## Install

Install from source with Cargo. It needs the [Rust toolchain](https://rustup.rs) 1.88 or later.

```sh
cargo install --git https://github.com/will-molloy/agent-office --locked
```

Or from a clone, `cargo install --path .`.

## Usage

```sh
agent-office
```

## License

[GPL-2.0](LICENSE)
