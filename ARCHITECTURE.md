# Architecture

How the code fits together.
[CONTRIBUTING.md](CONTRIBUTING.md) has the rules for changing it.

## Domain model

```mermaid
flowchart LR
    line["Transcript line"] -- "Events" --> apply["AgentState::apply"]
    rules["classify, tool_summary<br>RULES table"] -. "department and summary<br>for each tool call" .- apply
    apply --> state["AgentState"]
    state -- "Agent::from" --> agent["Agent"]
    agent -- "Presence::of(now)" --> presence["Presence<br>desk, Idle room or home"]
```

An agent is a coding session or one of its subagents.
Each agent has one transcript, and each transcript line becomes a `Line`: its time and the `Event`s it holds, such as a tool call, a tool result, a prompt or a reply.

The model turns lines into a place on screen in three steps.

1. `AgentState::apply` folds the `Event`s of each transcript line into the agent's state.
   The state tracks who the agent is (`Who`), its turn (`Turn`), the tool calls it waits on, and the room its work puts it in.
2. `Agent::from` builds an `Agent` from the state.
   `Agent` holds everything the view needs that doesn't depend on the time, such as the label, the model, the room and what the agent waits on (`Activity`).
3. `Presence::of` takes an `Agent` and the current time, and returns a `Presence`.
   An agent sits at its desk in its department, waits in the Idle room, or has gone home, depending on how long it has been idle.

Only step 3 reads the clock, and it takes the time as an argument.
Steps 1 and 2 never look at the time, so the same lines always give the same `Agent`.

## Tool calls

These modules decide what a tool call means.

- `rules` holds `RULES`, an ordered table of conditions and departments where the first match wins.
- `classify` picks a `Department` from a tool call by walking `RULES`.
  A call that matches no rule leaves the agent where it is.
- `tool_summary` turns a tool call into a short `ToolSummary`: the tool name and a short target, never file contents, full paths or full commands.
- `shell` splits shell commands into words for `classify` and `tool_summary`, without running or expanding them.

## Modules

| Module | Job |
| --- | --- |
| `domain::transcript` | What a transcript line says happened |
| `domain::agent` | The `Agent` the rest of the app reads, with who it is (`Who`), its turn (`Turn`) and what it waits on (`Activity`) |
| `domain::agent_state` | One agent's folded state, including the calls and background tasks it waits on |
| `domain::presence`, `domain::room` | Place an agent in a room at a given time |
| `domain::rules`, `domain::classify`, `domain::tool_summary` | Turn tool calls into departments and summaries |
| `shell` | Split shell commands into words |
| `text` | Measure and fit text to a width |
| `model_name` | Short model names, such as `opus-5.5` |
