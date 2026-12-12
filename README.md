<img src="assets/icon.svg" width="64" height="64" alt="">

# Mirror

Mirror puts Bible verses on screen during church services. The operator types
a reference (`jn 3 16`), moves through verses with the arrow keys, and Mirror
sends each verse as an NDI source, crossfaded, at 1080p, for OBS, vMix,
ProPresenter or anything else that receives NDI. Without any of those, it can
fill a projector itself.

## Install

Download the installer for your computer from the
[latest release](https://github.com/divineamunega/mirror/releases/latest):

- **Windows:** `Mirror_…_x64-setup.exe`. It installs for you only, no admin needed.
- **macOS:** `Mirror_…_aarch64.dmg`. Drag Mirror to Applications.
- **Linux:** `Mirror_…_amd64.deb` on Ubuntu or Debian, or the `.AppImage` on any
  distribution (make it executable and run it).

Mirror comes with the KJV, ASV and WEB, so it works straight away. Then:

1. Install [NDI Tools](https://ndi.video/tools/) (for the NDI runtime).
2. Start Mirror, then add the NDI source "Mirror" in your software. There are
   guides for [OBS](docs/user/obs-setup.md), [vMix](docs/user/vmix-setup.md)
   and [ProPresenter](docs/user/propresenter-setup.md), including getting the
   text sharp; [start here](docs/user/README.md) for anything else.
3. For other versions your church is licensed to use, put OpenLP Bible files
   (`.sqlite`) in Mirror's Bibles folder: `%APPDATA%\Mirror\bibles` on Windows,
   `~/.local/share/mirror/bibles` on Linux.

`mirror --help` lists the options (Bibles folder, source name, frame size).

| Key | Does |
| --- | --- |
| Enter | find the reference typed |
| ↑ ↓ | previous / next verse (across chapters and books) |
| Ctrl B | black the screen, or lift black |
| Ctrl L | clear the screen |
| Ctrl 1–9 | switch Bible version |
| Ctrl − / + | text size |

Mirror remembers what was live: after a crash or restart it comes back
showing the same thing.

## Release

`git tag v0.1.0 && git push --tags` builds the installers (AppImage and `.deb`,
Windows setup, macOS `.dmg`) and publishes them as a GitHub Release.

## Contribute

Bug reports, ideas and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md)
covers setting up, how the code is organised, and what a good pull request
looks like; [AGENTS.md](AGENTS.md) is the short map and
[docs/adr](docs/adr) holds the decisions behind it. Please follow the
[Code of Conduct](CODE_OF_CONDUCT.md), and report security problems
[privately](SECURITY.md).

## Licence

Mirror is licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT](LICENSE-MIT), at your option. Unless you say otherwise, any contribution
you submit is licensed the same way, with no additional terms.

The bundled Bibles are public domain (see [bibles/README.md](bibles/README.md)),
Open Sans is under the Apache License 2.0, and the window is built with
[Slint](https://slint.dev) under its royalty-free licence.

Created in [T3 Code](https://t3.codes).
