# 2. One renderer draws the output and the preview

Status: accepted

## Context

An operator must trust that the preview shows what OBS receives. A preview
drawn by the UI toolkit and an output drawn some other way always drift:
different fonts, wrapping and sizes.

## Decision

`mirror-render` draws every frame in pure Rust (tiny-skia and cosmic-text)
with a bundled font, never the system's. The control window's preview is the
frame sent to OBS, shrunk.

## Consequences

- Frames are identical on Linux and Windows, so golden-frame tests are exact
  enough to run everywhere.
- Text layout is ours to maintain (`mirror-core::layout`), not the toolkit's.
