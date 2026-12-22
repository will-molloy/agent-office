# Architecture

```mermaid
flowchart TB
    disk[("Transcripts<br>aidlc-state.md")] --> read
    disk -- "file events" --> notify["notify watcher"]
    notify -- "Message::Changed" --> read

    subgraph watch["Watch thread"]
        direction LR
        read["discover, tail, parse"] -- "Line" --> apply["AgentState::apply"]
        rules["classify, tool_summary<br>RULES table"] -.- apply
        apply --> from["Agent::from"]
    end

    from -- "Wake::Agents<br>Arc&lt;[Agent]&gt;" --> wake[["Wake channel"]]
    input["Input thread"] -- "Wake::Input" --> wake
    signals["Signal thread"] -- "Wake::Stop" --> wake
    wake --> main

    subgraph main["Main (UI) thread"]
        direction LR
        rows["Ui::rows<br>Presence::of(now)<br>Attention::of(now)"] --> draw["frame::draw"]
        draw --> pictures["pixel_office<br>scene, graphics"]
    end

    draw --> terminal["Terminal"]
    pictures -- "Kitty, iTerm2 or Sixel" --> terminal
    terminal -- "keys, clicks" --> input
    main -. "Rescan::request" .-> watch
```

## Overview

Data flows one way, from transcripts on disk to the frame.

The app runs on four threads, plus the one `notify` runs to deliver file events.

- The watch thread reads transcripts and publishes agents.
- The input thread forwards keys, clicks and resizes.
- The signal thread waits for a stop signal.
- The main (UI) thread draws the frame.

## Domain model

- An agent is a coding session or one of its subagents, and each has one transcript.
- `AgentState::apply` folds each transcript line into the agent's mutable state.
  - `classify` picks the room for each tool call, using the first match in its `RULES` table.
  - `tool_summary` shortens the call to its tool name and a short target.
- `Agent::from` builds an immutable `Agent` from the state.
- `Presence::of` says where the agent is at a given time: at its desk, in the Idle room or gone home.
- `Attention::of` says what the agent needs from the person, using the first match in its `RULES` table.

## Watch thread

- It wakes on file events and reads only the lines appended since the last read.
- It rescans every folder now and then, in case it missed an event.
- It polls when file events don't work, such as on some network drives.
- It publishes all the agents as one immutable `Arc<[Agent]>`, so the main thread needs no lock.

## Main (UI) thread

- It sleeps until there is input, new agents or a redraw due.
- It draws each frame from scratch.
  - `Ui::rows` sorts the agents into rows, with the ones that need attention first.
  - `frame::draw` draws the border, the office and the table.
- It turns input into a `Msg`, and `update` applies that to the `Ui`.

## Office art

- `pixel_office` draws the office when the terminal is capable of showing pictures and there is room.
- `ascii_office` draws it otherwise.

### ASCII office

- Each room is a box, with a small text sprite for each agent.
- When a room is too full for sprites, each agent gets one line.

### Pixel office

- `scene` holds most of the app's code. It is a pixel graphics engine built from scratch.
  - It draws everything from shaded boxes, with no image files.
  - Agents walk between places, and A* finds their way around the furniture.
- Each room has its own size, called a tier.
  - When a room runs out of places, it moves up a tier, which adds furniture and zooms out to fit.
  - It moves back down after enough agents leave.
  - Resizing the terminal refits every room to its panel.
- Each room has its own props, such as server racks in Dev and a jukebox in the Idle room.
  - Most are interactive. For example, agents write on the whiteboard and play pool.
- Each room is drawn once and cached, and the agents are drawn on top.
- `graphics` sends the pictures to the terminal.
- The theme can be changed with `--office-theme`.
- To create a theme, add a file to `src/scene/theme/` that sets:
  - `name` and `about`, which `--help` shows.
  - `palette`, the colours. Start from `Palette::STANDARD` and change the ones you want.
  - `style`, the floor, walls, windows and rugs. For example, `FloorPattern::Planks` gives a wooden floor.
    - For a new kind of floor or wall, add it to `style.rs` and draw it in `src/scene/room_shell/`.
- Then add the theme to `THEMES` in `src/scene/theme.rs`, and save a screenshot for its test.
- The holiday can be changed with `--holiday`.
- To create a holiday, add a file to `src/scene/holiday/` that sets:
  - `name` and `about`, which `--help` shows.
  - `on`, the dates it shows on.
  - `dress`, what it adds to each room. For example, `wall` hangs decorations on the back wall.
- Then add the holiday to `HOLIDAYS` in `src/scene/holiday.rs`, and save a screenshot for each theme.
