# 3. Every stateful decision is an explicit state machine

Status: accepted

## Context

Projection bugs happen mid-service and are hard to reproduce: a slow lookup
overwrites a newer verse, black is lifted by accident, an output stops and
nobody restarts it. They come from state scattered across flags and callbacks.

## Decision

Each piece of state is an enum with a pure `step(self, event) -> (Self,
effects)` in `mirror-core`: the live screen, the navigator, the output link
and frame pacing. Machines never read the clock or do IO; the shell passes
time in and performs the effects. Each machine lists its transitions as data
(`StateMachine::TRANSITIONS`), a test explores the real `step` and fails if the
table and code disagree, and `cargo xtask diagrams` turns the tables into
`docs/state-machines.md`.

## Consequences

- No `bool` fields or parameters (clippy enforces it): a flag is a state, so
  it goes in a machine.
- The core is deterministic, so a seeded simulation can run thousands of
  services with crashes and out-of-order replies in about a second.
- `cargo xtask ci` refuses IO, clocks or threads in `mirror-core`.
