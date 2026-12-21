# Glossary

The words Mirror's window, code and docs use, each with one meaning.

**Operator.** The person at the desk running Mirror during a service,
usually a trained volunteer.

**Reference.** What the operator types to find a verse: `jn 3 16`,
`1 cor 13`, `Ps 23:1`. Book names can be abbreviated.

**Version.** A Bible translation, such as KJV or WEB. Each one is an OpenLP
`.sqlite` file in a Bibles folder. Mirror bundles the public-domain KJV, ASV
and WEB; churches add the versions they're licensed for.

**Chapter.** The chapter the verse list shows. The arrow keys move through
its verses and carry on into the next or previous chapter, and across books.

**Slide.** One verse as it appears on screen: its text, and its reference
line ("John 3:16 KJV").

**History.** The last 9 references the operator looked up, newest first,
shown under the search box. Only a reference the operator typed, and that
was found, goes in; moving with the arrows or changing version adds
nothing. Looking one up again moves it to the top. **Recalling** an entry
(Alt 1–9, or a click) is the same as typing it again. Saved with live, so
it survives a restart, and never shown on the output. The operator can
clear it from Setup, which leaves live alone.

**Live.** What OBS is showing right now: the screen, the look and the output
size. Mirror saves it on every change, so a restart comes back showing the
same thing.

**Screen.** One of three things:
- **Showing:** a slide on the background.
- **Clear:** the background with no text.
- **Black:** pure black. Black remembers what to return to; choosing verses
  while black changes that, but never lifts black by accident.

**Look.** How the screen is drawn: background, darkening, text size,
text colour, and whether the reference line is shown.

**Background.** A solid colour or top-to-bottom gradient behind the text
(Black, Night, Deep blue, Plum, Forest, Ember).

**Darken.** How much the background is darkened under the text, 0% to 90%.

**Text size (scale).** Relative to the largest size that fits the screen,
50% to 200%.

**Fade.** The crossfade from one picture to the next. Between fades Mirror
repeats the last frame slowly, which tells OBS the source is alive.

**Output.** Somewhere frames go. Each output is switched on or off on its
own, and every output that's on shows the same live and the same frame:
- **NDI:** an NDI source for OBS, vMix, ProPresenter or any other
  receiver, named "Mirror" unless started with
  `--name`.
- **Display:** a monitor Mirror fills edge to edge, such as a projector
  on an extended desktop. Never the operator's own monitor.

**Output size.** The size of the frames OBS receives, such as 1920×1080.
It matches the primary monitor until the operator picks one (a preset or a
custom size); a size the operator picks always wins. Always even, as NDI and
OBS need: an odd width or height is rounded down. Text is sharpest when it
matches OBS's canvas.

**Setup.** Which outputs are on, and the output size: chosen before a
service, under the window's Setup tab, away from the live controls. Saved
on its own; never part of live.

**Link.** The output's connection to NDI. It retries on its own after a
failure, forever; only a missing NDI runtime waits for the operator, and
only the operator switches it off.

**Health.** The strip at the bottom right of the window that says, for
each output that's on, whether it's getting through: a receiver taking
NDI, the display showing. Quiet when all is well or an output is switched off, loud
when one isn't getting through.

**Tally.** The LIVE / BLACK / CLEAR badge showing what's live.

**Receiver.** Something taking the NDI source: OBS, vMix, ProPresenter and
the like. The window never assumes which.

**Preview.** The small copy of the output in Mirror's window, drawn from the
same frames OBS receives.

**Golden frame.** A committed PNG of what a given live state must render to.
The renderer's tests compare against them.

**Simulation.** Thousands of random operator sessions run against
`mirror-core`, checking the rules that must always hold.

**State machine.** An enum with a pure `step` function and a table of its
transitions. Every stateful decision in Mirror is one; see
[state-machines.md](state-machines.md).
