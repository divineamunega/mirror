# 4. Tests check real behaviour, a few at a time

Status: accepted

## Context

Mirror has to be reliable, but a big suite of narrow unit tests and mocks
breaks on every refactor and still misses what goes wrong during a service.

## Decision

A few tests, each covering a real behaviour end to end:

- **Simulation** (`mirror-core/tests/simulation.rs`): seeded random services
  with crashes, lost and out-of-order replies, checked against invariants.
- **Transitions** (`mirror-core/tests/transitions.rs`): every machine matches
  its table.
- **Golden frames** (`mirror-render/tests/frames.rs`): a handful of real
  frames, blessed with `MIRROR_BLESS=1`.
- **Real Bibles** (`mirror-bible/tests`): actual OpenLP sqlite files.
- **NDI** (`mirror-ndi/tests/loopback.rs`, `mirror/tests/service.rs`): frames
  go through the real NDI runtime to a receiver standing in for OBS.

No mocks (cargo-deny bans mockall). Property tests guard the parsers.

## Consequences

- The default suite runs in a few seconds. Long simulations and mutation
  testing run nightly.
- A failing seed is reproduced with `MIRROR_SIM_SEED=<seed>`.
