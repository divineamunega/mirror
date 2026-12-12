# Mirror

Bible verses for church services, drawn in Rust and sent to OBS as an NDI
source. Read `PRODUCT.md` before touching the window, and `docs/adr/` before
changing how things fit together. `docs/glossary.md` defines the domain words
(live, slide, look, black); use them in code and in the window. Volunteers'
guides live in `docs/user/`; update them when the window or setup changes.

## Layout

- `crates/mirror-core`: pure logic. Every stateful decision is a state machine
  here (`live`, `navigator`, `link`, `fade`), plus reference parsing and text
  layout. No IO, clock, or threads (`cargo xtask ci` checks).
- `crates/mirror-bible`: reads OpenLP `.sqlite` Bibles.
- `crates/mirror-render`: draws frames with a bundled font. The only drawing code.
- `crates/mirror-ndi`: loads the NDI runtime at run time. The only `unsafe`.
- `crates/mirror`: the app. `shell.rs` runs the engine, `pace.rs` paces and
  fades frames for every output, `output.rs` is the supervised NDI thread,
  `store.rs` saves what's live and the setup, `ui/main.slint` is the window.
- `xtask`: `cargo xtask ci | diagrams | mutants`.
- `bibles/`: the public-domain Bibles (KJV, ASV, WEB) shipped with the app.

## Checks

- `cargo xtask ci`: everything CI runs (format, TOML, spelling, dependency
  and purity rules, clippy, cargo-deny, machete, tests). Run it before handing
  work back.
- `cargo nextest run --workspace`: just the tests, a few seconds.
- Tools: `cargo binstall cargo-nextest cargo-deny cargo-machete cargo-mutants taplo-cli typos-cli`.

## Rules that aren't obvious from the code

- New state goes in a `mirror-core` machine: an enum, a pure `step`, and a
  `TRANSITIONS` entry for each edge. Then run `cargo xtask diagrams`. Clippy
  rejects `bool` fields and parameters: a flag is a state.
- New dependencies must be added to `DEPENDENCIES` in `xtask/src/main.rs`.
- Tests cover behaviour end to end; don't add narrow unit tests or mocks.
  Extend the simulation's invariants, or add a golden frame.
- Golden frames: after an intended rendering change, `MIRROR_BLESS=1 cargo
  nextest run -p mirror-render`, then look at the PNGs in
  `crates/mirror-render/tests/golden/` before committing.
- Simulation: a failing seed reruns with `MIRROR_SIM_SEED=<seed>`; more seeds
  with `MIRROR_SIM_SEEDS=<count>`.
- NDI tests skip without the NDI runtime unless `MIRROR_REQUIRE_NDI=1`.
- Only public-domain Bibles are committed: `bibles/` (shipped with the app,
  see its README) and the few verses in test fixtures. Never a copyrighted one.
