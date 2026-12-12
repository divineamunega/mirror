# 8. Mirror can also fill a display itself

Status: accepted

## Context

0001 made OBS the only thing that drives screens. But some churches Mirror
is given to have no OBS: they plug a projector into the laptop, set Windows+P
to Extend, and expect the verse full screen on it. Churches with OBS
sometimes want a screen OBS doesn't feed, such as a stage monitor.

## Decision

Mirror has two kinds of output, NDI and Display, each switched on or off
on its own in the window's setup (not part of live). Every output that's on
shows the same live, drawn by the one renderer (0002); each is drawn at its
own size, so a Display gets its monitor's resolution while NDI keeps the
output size. There is at most one Display.

The Display is a borderless full-screen window on a monitor the operator
picks. It never covers the operator's monitor: Mirror never picks a monitor
itself, and if the chosen monitor goes away, or Mirror's own window moves
onto it, the Display waits, health says why, and it comes back on its own.
It never takes keyboard focus. That holds strictly on Windows; on Wayland,
which can't refuse focus, Mirror asks for focus back.

## Considered options

- **OBS only (0001, 0007).** Leaves churches without OBS unable to use
  Mirror at all.
- **Serving a web page to TVs (the old 0007).** Still dropped: a network hop
  is exactly what 0001 removed.
- **A separate look for a stage display.** Doubles the live and look state;
  left for later.
- **One frame scaled to every output.** Blurs text and stretches 16:9 onto
  4:3 projectors.

## Consequences

- The Display gets its own `mirror-core` machine (off, waiting, showing),
  with simulation invariants for "never on the operator's monitor" and
  "comes back when the monitor returns".
- Health shows one mark per output that's on; the tally stays single, since
  live is shared.
- With both outputs on at different sizes, fades are drawn twice.
