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

Data flows one way, from transcripts on disk to the frame.
This file covers the shape of the app and the rules that hold it together.
The doc comments in each module cover how it works.

## Threads

- The **watch thread** reads the transcripts and publishes the agents.
- The **input thread** forwards keys, clicks and resizes.
- The **signal thread** waits for a stop signal.
- The **main thread** owns the terminal and the UI state, and draws every frame.

The first three send a `Wake` down one channel, so the main thread sleeps until something happens or a redraw is due.
Agents are published as a new immutable slice, so no thread takes a lock to read them.

## Modules

| Module | Job |
| --- | --- |
| `source` | Finds transcripts, reads the lines appended to them and publishes agents |
| `domain` | Decides what an agent is doing, which room it is in and whether it needs attention |
| `ui` | Lays out the frame, holds the UI state and applies input to it |
| `scene` | Draws the pixel office: rooms, furniture and moving agents |
| `graphics` | Sends the pixel office to the terminal over Kitty, iTerm2 or Sixel |
| `aidlc` | Optional adapter that takes a session's room from its AI-DLC state file |

## Transcripts to agents

- File events trigger reads, and a slow timer catches the events that go missing.
  Without file events, such as on some network drives, the watch thread polls.
- Only appended lines are read, so the cost follows new activity and not total history.
- Each line folds into the state of its agent, and the state builds an immutable `Agent`.
- Two `RULES` tables hold the decisions, and the first match wins.
  `classify` picks the room for a tool call, and `attention` picks what an agent needs from the person.
- An `Agent` holds nothing that depends on the time.
  Only `Presence::of` and `Attention::of` do, and they take the time as an argument, so the same transcripts and `--now` always give the same frame.

## Agents to a frame

- Each pass draws the whole frame from the agents and the UI state.
- Drawing returns where everything clickable landed, and the next input event is matched against that.
- Input becomes a message, and `update` applies it to the UI state.
  Side effects, such as opening a link, come back as values for the main loop to run.
- `--snapshot` skips the threads and prints one frame as text.

## Office

The office is pixel art when the terminal can show pictures and there is room for it, and ASCII art otherwise.

- The room behind the agents is drawn once and cached, and only what moves is drawn again.
- An agent's look, desk and gestures come from a hash of its transcript's path and the time.
  `scene` keeps only where each agent is, so it walks to a new place instead of jumping.
