<img src="assets/icon.svg" width="64" height="64" alt="">

# Mirror

Mirror puts Bible verses on screen during church services. The operator types
a reference (`jn 3 16`), moves through verses with the arrow keys, and Mirror
sends each verse to OBS as an NDI source, crossfaded, at 1080p.

## Run it

1. Install [NDI Tools](https://ndi.video/tools/) (for the NDI runtime) and the
   [DistroAV](https://github.com/DistroAV/DistroAV) plugin for OBS.
2. Mirror comes with the KJV, ASV and WEB. For other versions your church is
   licensed to use, put OpenLP Bible files (`.sqlite`) in Mirror's Bibles folder:
   `%APPDATA%\Mirror\bibles` on Windows, `~/.local/share/mirror/bibles` on Linux.
3. `cargo run --release`, then add an NDI Source in OBS and pick "Mirror".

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

`git tag v0.1.0 && git push --tags` builds Mirror for Linux, Windows and
macOS and publishes the downloads as a GitHub Release.

## Develop

See [AGENTS.md](AGENTS.md) for the layout and checks, and
[docs/adr](docs/adr) for the decisions behind them. `cargo xtask ci` runs
everything CI does.

Created in [T3 Code](https://t3.codes). The window is built with
[Slint](https://slint.dev) under its royalty-free licence.
