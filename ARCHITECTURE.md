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

## Threads

- The watch thread reads transcripts and publishes agents.
  - `notify` runs one more thread to deliver file events to it.
- The input thread forwards keys, clicks and resizes.
- The signal thread waits for a stop signal.
- The main thread owns the terminal and the `Ui`, and draws every frame.
- The other three send a `Wake` down one channel, so the main thread waits on one receiver.
  - It also wakes on a redraw timer, so ages and animation stay current.

## Data flow

- Data moves one way, from transcripts to the frame.
  - The only message back is `Rescan::request`, which carries no data.
- The watch thread publishes each batch as a new `Arc<[Agent]>`.
  - The main thread reads it without a lock.
- Input becomes a `Msg`, and `update` applies it to the `Ui`.
  - Side effects such as opening a link come back as an `Effect` for the main loop to run.
- `frame::draw` returns `Hits`, which says where each clickable thing landed.
  - The next input event is matched against the `Hits` of the last frame.

## Modules

| Module | Job |
| --- | --- |
| `source` | Finds transcripts, reads appended lines, publishes agents |
| `domain` | Decides an agent's room, presence and attention |
| `ui` | Holds the `Ui` state, applies input, lays out the frame |
| `scene` | Draws the pixel office: rooms, furniture, moving agents |
| `graphics` | Sends the pixel office to the terminal |
| `aidlc` | Optional adapter that takes a room from `aidlc-state.md` |

## Transcripts to agents

- File events trigger reads, and a full rescan every `FULL_SCAN_EVERY` catches missed events.
  - Without file events (for example on some network drives), the thread polls.
- After the first read, only appended bytes are read, so cost follows new activity and not history.
- `AgentState::apply` folds each `Line` into the state of its agent.
- `Agent::from` builds an immutable `Agent` from that state.
- `classify` picks the room for a tool call, and `Attention::of` picks what the person needs to do.
  - Both walk a `RULES` table, and the first match wins.

## Clock

- `Agent` holds nothing that depends on the time.
- `Presence::of` and `Attention::of` take the time as an argument.
  - They run on the main thread, in `Ui::rows`.
- `--snapshot` skips the threads and prints one frame at `--now`, so it is reproducible.

## Office

- `frame::draw` picks pixel art when the terminal draws pictures and the office fits.
  - `Pictures::detect` asks the terminal at startup, and `--art` overrides it.
  - Otherwise it draws `ascii_office`.
- `scene` turns agents into avatars, each with a position that persists between frames.
  - An avatar walks to a new place instead of jumping.
  - A hash of the transcript path seeds its look, desk and gestures.
- A room's background is drawn once per camera and reused.
  - With Kitty, an unchanged room sends no pixels.
  - Zoom and pan change the camera, so they redraw the background.
