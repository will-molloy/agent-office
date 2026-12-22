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
The watch thread turns transcripts into agents, and the main (UI) thread turns agents into a frame.
The only message that goes the other way is a rescan request, and it carries no data.

The app runs on four threads, plus the one `notify` runs to deliver file events.

- The watch thread sleeps until a file event or a timer wakes it, reads the disk and publishes the agents.
- The input thread blocks on `event::read` and forwards each key, click and resize.
- The signal thread waits for a stop signal.
  On Windows it checks a flag every 250 ms instead.
- The main thread runs the main loop, which owns the terminal and the `Ui`.

The other three threads each send a `Wake` down one channel, so the main loop waits on a single receiver.

## Domain model

An agent is a coding session or one of its subagents.
Each agent has one transcript, and each transcript line becomes a `Line`: its time and the `Event`s it holds, such as a tool call, a tool result, a prompt or a reply.

- `AgentState::apply` folds the `Event`s of each line into the agent's state.
  The state tracks who the agent is (`Who`), its turn (`Turn`), the tool calls it waits on, and the room its work puts it in.
  It also tracks the session's pull requests (`domain::metadata::pr`), read from its own `gh pr` and `glab mr` output and from PR link lines, and its token usage (`domain::metadata::tokens`).
- `Agent::from` builds an `Agent` from the state.
  `Agent` holds everything the view needs that doesn't depend on the time, such as the label, the model, the room and what the agent waits on (`Activity`).
- `Presence::of` takes an `Agent` and the current time, and returns a `Presence`.
  An agent sits at its desk in its department, waits in the Idle room, or has gone home, depending on how long it has been idle.
- At a desk or in the Idle room, the `Presence` also carries the agent's `Attention`, if it has one.
  An agent that has gone home needs no attention.

Only `Presence::of` and `Attention::of` read the clock, and they take the time as an argument.
The same lines always give the same `Agent`.

`attention` decides what an agent needs from the person.
`Attention::of` walks its private `RULES` table, and the first rule that matches gives the agent's one `Attention`.
Sticky attention keeps a transcript tracked past `--window` for up to `--keep-attention`.

`apply` asks two modules what each tool call means.

- `classify` picks a `Department` by walking its private `RULES` table, where the first match wins.
  A call that matches no rule leaves the agent where it is.
- `tool_summary` turns the call into a short `ToolSummary`: the tool name and a short target, never file contents, full paths or full commands.

## Watch thread

`Watch` tracks each transcript modified within `--window`, with a `Tail` and an `AgentState` for each.
`thread::spawn` runs it on a thread of its own, which reads on file events.

- A `notify` watcher on the root sends each change to the thread as a `Message`.
  The thread gathers each burst for `DEBOUNCE`.
  Then `Watch::poll_paths` reads the lines appended to the tracked transcripts that changed.
- `Watch::rescan` asks `Discovery::find` for the transcripts in the window.
  It drops transcripts that left the window, starts tracking new ones, polls, and rereads each working directory's `aidlc-state.md` once.
  - A `Scan::Partial` skips project and `subagents` folders modified before the window, unless they hold a transcript the last scan found.
  - A `Scan::Full` looks in every folder, which catches an old transcript that starts changing again.
- The thread picks the scan.
  - An untracked transcript or a new folder asks for a partial rescan, at most once per `RESCAN_RATE_LIMIT`.
  - A full rescan runs every `FULL_SCAN_EVERY`, which also catches missed events.
  - `Rescan::request` from the main loop runs a full rescan at once.
- `Discovery::find` also finds transcripts past the window but within `--keep-attention`.
  `Watch::rescan` reads each one, keeps it while its agent has sticky attention, and otherwise settles it until its modified time changes.
- When the watcher can't start or fails, such as on some network drives, the thread polls instead.
  A partial rescan runs every `RESCAN_RATE_LIMIT`, which also reads every tracked transcript.
- A new transcript is read from its last `BACKLOG_BYTES`.
  Its start time comes from its first lines.
  `track` reads the part before that once, keeping only the lines that can name a pull request, title the session or report token usage, so those survive a long transcript.
- `parse` turns each JSON line into a `Line`, and `AgentState::apply` folds it in.
- After a pass that changed anything, or after a requested rescan, it builds an `Agent` from each state and publishes them all as one `Arc<[Agent]>`, ordered by transcript path.
- It stops when the main loop's receiver is gone or the `Rescan` handle is dropped.

Each publish is a new immutable slice, so the main loop reads it without a lock.
Between events the thread sleeps, so an idle office costs one full rescan every `FULL_SCAN_EVERY`.

`aidlc` is an optional adapter.
When a session's working directory has an AI-DLC `aidlc-state.md`, its active agent's role decides the session's room.

## Main (UI) thread

`run::run` sleeps on the `Wake` channel until one of these wakes it.

- `Wake::Input` brings a key, click or resize.
- `Wake::Agents` brings the watch thread's latest agents.
- `Wake::Stop` brings a stop signal.
- The redraw timer fires every `REDRAW_EVERY` while there are agents, so ages and statuses stay current and the sprites step.
- While the pictures animate, it also wakes at their frame interval, plus one frame after.

Events already queued are applied before the next draw, so a burst of wheel or drag events costs one frame.
Each pass draws the frame from scratch.

- `Ui::rows` pairs each `Agent` with its `Presence`, age and ticket key in a `Row`.
  `domain::metadata::ticket` finds the key in the agent's branch, else its folder, with the `--ticket-pattern`.
  It groups the rows as need attention, working, idle, then home.
  It sorts the need attention group newest first, and the others by the chosen `Sort`.
- `Ui::reconcile` repairs the selection after agents come and go.
- `frame::draw` draws the border with the header counts and key hints, the office when it fits, and the table.
  [Office art](#office-art) covers the office.
  It fits every text with `text::fit`, so nothing clips.
  It returns `Hits`, which records where each clickable agent landed, where the table and the pictures are, and the `Divider` between office and table.
  `divider::Split` says how tall the office is, within limits that keep the table and the office's pictures whole.
- With `--bell`, a drawn frame that shows attention the last drawn frame didn't rings the terminal bell once.

Input goes back through the same state.

- `input::message` turns an input event into a `Msg`, using the `Hits` from the last draw.
- `update` applies the `Msg` to the `Ui`, which holds the sort, the selected agent, the selected cell, the office's zoom and its split with the table.
  It may return an `Effect`, which is `Quit`, `Rescan` or `Open`.
- On `Open`, the main loop hands the PR link, or the ticket link the `--ticket-url` template fills, to `open_url`.

A stop signal ends the loop, so the terminal is restored on the way out.
If the process is still running `STOP_GRACE` later, the signal thread exits it.

`--snapshot` skips the threads.
`run::snapshot` rescans once on the calling thread, places the agents at `--now` or the current time, and prints one frame as text.

## Office art

`frame::draw` picks the office to draw.

- `pixel_office` draws it when the terminal draws pictures and the office fits.
  `Pictures::detect` asks the terminal for its protocol at startup, and `--art` can force pixel or ASCII art.
- `ascii_office` draws it otherwise.
- Both lay out their rooms with the grid and titles in `office`.

### ASCII office

- `ascii_office` draws the office as six room boxes.
  Its `occupants` draws the agents in each box.
  When every agent fits as a card, each gets its sprite with its name under it.
  Otherwise each gets one line with its sprite's face and its name, and the last line says how many more there are when even those don't fit.
- `ascii_office::sprites` holds the sprites as data.
  `Animation::of` picks an animation from the agent's `Presence`, such as typing at a Dev desk, snoozing while idle at a desk, or sipping in the Idle room.
  Each animation has a few frames of `ROWS` rows and `WIDTH` columns.
  `sprites::step` turns the time into the frame to show, so the sprites advance on each redraw and a snapshot at `--now` is always the same.

### Pixel office

- `pixel_office` draws six room panels, and `graphics` sends their pictures after the frame.
- `scene` turns the agents into each room's tier, camera and places, and `scene::render` draws the pictures from shaded boxes.
  `render` composes each picture from the room's layers, which start with `room_shell`, the floor, back wall and windows.
- `scene::theme::Theme` is the closed set of office looks, and `--office-theme` picks one for every room.
  A theme gives a `scene::palette::Palette`, which holds every colour the scene draws in as plain data, and a `room_shell::style::Style`, which says how the shell is built.
  Each camera carries its theme, and every `Raster` draws in the palette of its camera's theme.
- `room_shell` lays out the floor pattern, wall finish and openings in floor coordinates, so a pattern lines up with the furniture grid and doesn't move when the view zooms or pans.
- A glow is a small picture that steps on the beat over the cached layers, such as a torch's flame.
  A `Layout` lists its glows once, and `compose` and the Kitty placements draw each one in order of depth, so the cached background stays still.
  A backend that doesn't animate draws every glow on its first frame.
- `scene::holiday::Holiday` is the closed set of holidays, each with a window of dates and decorations over whichever theme is active.
  `--holiday` picks one or follows the local date, and `Holiday::on` decides from a date alone.
  A holiday draws on the floor and wall, stands `Decor` pieces among the furniture so they sort by depth like it, lists glows, and gives agents `Headwear`.
  It may also map the palette, as Halloween's night does.
- Every image cache keys on the camera, which holds the theme and the holiday, so a picture never mixes either.
- `examples/render_rooms.rs` renders every room to PNGs through this drawing code, to review a visual change (see CONTRIBUTING.md).
- Each room's picture is drawn once per camera and cached, and the agents are drawn on top each frame.
- The wheel zooms every room by one `scene::view::View`, which scales each camera over the same floor, about the point under the pointer, and holds the whole picture over the panel.
  Dragging with the middle button pans every room by the same fraction of its panel, and the pan is held to the picture's edges.
  Places stay where they are, and a new view redraws the cached pictures like a new camera does.
  The ASCII office has no zoom, since its boxes are cells.
- With Kitty, the agents are separate placements that move, so an unchanged room sends no pixels.
- `scene::avatar` is an agent as it appears in the scene. `whereabouts` holds where it is, such as placed or walking, `motion` moves it on when its room or place changes, and `draw` draws it.
  `walkway` routes walks between places and through the doors, so agents walk between rooms instead of jumping.
  `pairing` keeps what each game player follows, and changes it when a partner joins or leaves, so a game begins and ends cleanly.
- `scene::uses` says what agents do at each fixture, and `scene::acts` picks the gesture each agent plays on each beat, alone or in step with a partner.
  Each prop's gestures live in its module under `scene::props`, with how they hold the body and what they hold, and `scene::gesture` dispatches to them.
- `scene::room_frame` works out each room's frame from its avatars: the agents as drawn, and what each game table shows.
- `scene::game_table` finds the players at a game table and hands them to the game, which owns its balls.
  `props::pool::game` works out where each player stands and what it does from the clock alone, walking round the table along `props::pool::positions`, `props::pool::handover` and `props::table_tennis::handover` carry a player from one game to the next when a partner joins or leaves, and `props::pool::balls` and `props::table_tennis::ball` draw the balls.
