# Contributing to Mirror

Thanks for helping. Mirror runs live in church services, so the bar is
simple: **it must never surprise the person at the desk mid-service.** Every
rule below follows from that.

## Before you start

- **Bugs:** [open an issue](https://github.com/divineamunega/mirror/issues/new/choose)
  with what you did, what happened, and Mirror's version (from the
  installer's name, or the release you downloaded).
- **Features or bigger changes:** open an issue first so we can agree on the
  shape before you write code. Read [PRODUCT.md](PRODUCT.md) (who Mirror is
  for) and [docs/adr](docs/adr) (decisions already made) — a change that goes
  against an ADR needs a new ADR, not just a patch.
- **Small fixes** (typos, docs, an obvious bug): just send the pull request.
- **Security problems:** don't open a public issue; see [SECURITY.md](SECURITY.md).

## Set up

1. Install Rust with [rustup](https://rustup.rs). The repository pins the
   toolchain in `rust-toolchain.toml`, so the right version installs itself.
2. On Linux, install the libraries the window needs:
   - Debian/Ubuntu: `sudo apt install libfontconfig-dev libxkbcommon-dev`
   - Fedora: `sudo dnf install fontconfig-devel libxkbcommon-devel`
3. Optional: the [NDI runtime](https://ndi.video/tools/) to see real output in
   OBS. Without it Mirror still runs and the NDI tests skip.
4. Tools for the full check:
   `cargo binstall cargo-nextest cargo-deny cargo-machete cargo-mutants taplo-cli typos-cli`

Run the app with `cargo run -p mirror`. It finds the bundled Bibles in
`bibles/` automatically in debug builds.

## How the code is laid out

[AGENTS.md](AGENTS.md) is the short map of the crates and the rules; read it
once. The essentials:

- **`mirror-core` is pure.** No IO, clock, threads or randomness. All logic
  that decides something lives here, so it can be tested fast and exactly.
- **State is explicit.** New state is a `mirror-core` machine: an enum, a pure
  `step`, and a `TRANSITIONS` entry for each edge. Then run
  `cargo xtask diagrams` to update [docs/state-machines.md](docs/state-machines.md).
  Clippy rejects `bool` fields and parameters: a flag is a state.
- **One place for each kind of work.** Drawing only in `mirror-render`,
  `unsafe` only in `mirror-ndi`, Bible files only in `mirror-bible`.
- **New dependencies** must be justified in the pull request and added to
  `DEPENDENCIES` in `xtask/src/main.rs`. Fewer is better.

## Tests

Tests check behaviour end to end, the way a volunteer would notice it. No
narrow unit tests, no mocks. To cover something new:

- extend the **simulation's invariants** (random operator sessions in
  `crates/mirror-core/tests/simulation.rs`), or
- add a **golden frame** for a rendering change: run
  `MIRROR_BLESS=1 cargo nextest run -p mirror-render`, **look at** the new PNGs
  in `crates/mirror-render/tests/golden/`, and commit them.

A failing simulation seed reruns with `MIRROR_SIM_SEED=<seed>`.

## Checks

`cargo xtask ci` runs everything CI runs: format, TOML, spelling, the
dependency and purity rules, clippy, cargo-deny, unused dependencies, and the
tests. It's heavy; `cargo nextest run --workspace` is the quick loop, and CI
runs the full set on Linux, Windows and macOS for every pull request, so you
don't have to.

## Bibles

Only **public-domain** text is ever committed: the KJV, ASV and WEB in
`bibles/` and a few verses in test fixtures. Never add a copyrighted
translation (NIV, ESV, NKJV, AMP, …), not even for a test. Churches add their
licensed versions to their own Bibles folder.

## Pull requests

- One change per pull request, with a description of what a volunteer would
  notice and how you checked it (screenshots for anything visible).
- Write commit messages as plain sentences about the effect
  ("Keep the verse live when NDI restarts"), not the mechanics.
- Keep the window's tone: calm, exact, no jargon. See PRODUCT.md.

## Licence

Mirror is dual-licensed under [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE). Unless you say otherwise, any contribution you
submit is licensed the same way, with no additional terms.

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).
