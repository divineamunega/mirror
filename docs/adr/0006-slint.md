# 6. The control window is Slint

Status: accepted

## Context

Mirror runs on Windows and Linux and should be one native binary that starts
in under a second, with no web runtime.

## Decision

The window is written in Slint, under Slint's royalty-free licence for
desktop applications. Rendering of frames stays in `mirror-render` (see 0002);
Slint only draws the controls and shows the preview.

## Consequences

- The royalty-free licence asks for attribution (an "About Slint" or a notice
  on the project's public page); keep it when publishing.
- Slint sets the minimum Rust version (1.95 for Slint 1.19).
