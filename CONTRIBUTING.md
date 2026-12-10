# Contributing to Mirror

Thanks for helping. Mirror runs live in church services, so the bar is
simple: **it must never surprise the person at the desk mid-service.**

## What's welcome

**Send a pull request for:**

- bug fixes, especially anything that loses the operator's place, drops the
  output, or crashes;
- fixes for a particular OS, OBS, DistroAV or NDI setup;
- accessibility and keyboard fixes;
- docs, including [user guides](docs/user) for volunteers;
- reading more Bible formats, as long as the text you test with is public
  domain.

**Open an issue first for:**

- new features, and changes to how the window looks or behaves. Mirror is
  meant to stay calm and predictable for volunteers (see
  [PRODUCT.md](PRODUCT.md)), so let's agree on the shape before you write it;
- anything that goes against a decision in [docs/adr](docs/adr). That needs
  a new ADR, not just a patch.

**Please don't:**

- add a copyrighted Bible (NIV, ESV, NKJV, AMP, …), not even in a test.
  Only public-domain text is committed; churches add their licensed versions
  to their own Bibles folder;
- report security problems in public. See [SECURITY.md](SECURITY.md).

Search the [open issues and pull requests](https://github.com/divineamunega/mirror/issues)
first. Testing an existing pull request and saying what you saw often helps
more than a new one.

## Set up

1. Install Rust with [rustup](https://rustup.rs). `rust-toolchain.toml`
   pins the version, so the right one installs itself.
2. On Linux, the window's libraries:
   - Debian/Ubuntu: `sudo apt install libfontconfig-dev libxkbcommon-dev`
   - Fedora: `sudo dnf install fontconfig-devel libxkbcommon-devel`
3. Optional: OBS, [NDI Tools](https://ndi.video/tools/) and DistroAV, to see
   real output ([setup guide](docs/user/obs-setup.md)). Without NDI, Mirror
   still runs and the NDI tests skip.

Run it with `cargo run -p mirror`. Debug builds find the bundled Bibles in
`bibles/` on their own.

## Find your way around

- [AGENTS.md](AGENTS.md): the map of the crates and the code rules (explicit
  state machines, a pure `mirror-core`, how tests are written). It's short;
  read it once, whether you use an AI agent or not.
- [docs/glossary.md](docs/glossary.md): what words like *live*, *slide*,
  *look* and *black* mean here.
- [docs/state-machines.md](docs/state-machines.md): diagrams of every state
  machine, generated from the code.
- [docs/adr](docs/adr): the decisions behind the design, and why.

## Check your work

`cargo nextest run --workspace` runs the tests in a few seconds.
`cargo xtask ci` runs everything CI runs (it needs
`cargo binstall cargo-nextest cargo-deny cargo-machete taplo-cli typos-cli`).
You don't have to run it: CI runs the full set on Linux, Windows and macOS
for every pull request.

For anything visible, try it in the real app, and include a screenshot or
short video in the pull request.

## Pull requests

- One problem per pull request.
- Say what changes for the person at the desk, and how you checked it.
  "Tests pass" on its own doesn't say whether the change works.
- Write commit messages as plain sentences about the effect ("Keep the verse
  live when NDI restarts"), not the mechanics.
- Keep the window's words calm and plain, with no jargon.

## Licence

Mirror is dual-licensed under [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE). Unless you say otherwise, any contribution you
submit is licensed the same way, with no additional terms.

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).
