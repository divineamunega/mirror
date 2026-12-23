---
name: Mirror
description: Put Bible verses on church screens, projectors, and livestreams live.
colors:
  paper: "oklch(13.6% 0.006 250)"
  paper-elevated: "oklch(18.6% 0.013 256)"
  paper-interactive: "oklch(22.4% 0.017 262)"
  ink: "oklch(97.5% 0.006 262)"
  ink-secondary: "oklch(84.5% 0.015 262)"
  ink-muted: "oklch(72% 0.02 264)"
  rule: "oklch(27.5% 0.02 264)"
  rule-strong: "oklch(39% 0.032 268)"
  logo-blue: "oklch(65.2% 0.172 259)"
  logo-blue-hover: "oklch(72% 0.152 259)"
  logo-blue-ink: "oklch(14% 0.02 262)"
  logo-cyan: "oklch(79% 0.104 217)"
  logo-lavender: "oklch(78.4% 0.114 299)"
  logo-violet: "oklch(60.6% 0.219 293)"
  surface-indigo: "oklch(59% 0.197 273)"
typography:
  display:
    fontFamily: "Bricolage Grotesque, ui-sans-serif, system-ui, sans-serif"
    fontSize: "clamp(2.875rem, 5.2vw + 0.85rem, 5.25rem)"
    fontWeight: 700
    lineHeight: 1.01
    letterSpacing: "-0.03em"
  section:
    fontFamily: "Bricolage Grotesque, ui-sans-serif, system-ui, sans-serif"
    fontSize: "clamp(2rem, 2.7vw + 0.9rem, 3.35rem)"
    fontWeight: 700
    lineHeight: 1.04
    letterSpacing: "-0.028em"
  title:
    fontFamily: "Bricolage Grotesque, ui-sans-serif, system-ui, sans-serif"
    fontSize: "1.953rem"
    fontWeight: 700
    lineHeight: 1.15
    letterSpacing: "-0.02em"
  body:
    fontFamily: "Switzer, ui-sans-serif, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "Switzer, ui-sans-serif, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 500
    lineHeight: 1.4
  code:
    fontFamily: "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.4
rounded:
  key: "8px"
  inner: "10px"
  card: "16px"
  pill: "999px"
spacing:
  xs: "8px"
  sm: "12px"
  md: "16px"
  lg: "24px"
  xl: "40px"
  2xl: "64px"
  3xl: "96px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
    rounded: "{rounded.inner}"
    height: "52px"
---

# Design System: Mirror

## Overview

**Creative North Star: "A lit screen in a dark room."**

The logo is an M and its reflection across a line. The site is that idea at
full size: the view from the booth at the back of a church. The screen glows on
the front wall, the congregation is silhouetted against it, and it's reflected
down the aisle. The screen is the only light, so the whole room takes the colour
of the slide on it and goes dark on Black. The page ends the way it begins, with
the name standing on the floor and its reflection in the footer.

The demo is the pitch. The headline is itself a slide on the screen, and typing
a reference replaces it with that verse, from the Bibles the app ships.

## Colour

- **The room** (`paper`): the page, a step darker than the logo's tile.
- **The lit screen** (`#2d6cf0` to `#2547cf`, top to bottom, `TITLE_LOOK`): the
  logo's blue, with no violet. Only the opening slide and the download section.
- **Lit keys** (`oklch(51% 0.2 264)`): the keys that do something.
- **Verse slides** use the app's own backgrounds, copied from
  `crates/mirror/src/looks.rs`. Never invent one.
- **The app's window** uses the app's palette (`--app-*`), copied from
  `crates/mirror/ui/main.slint`, including its red LIVE tally. Those colours
  stay inside the window.
- `logo-cyan` marks focus and hover.

## Typography

- **Bricolage Grotesque** for headings, the opening slide and key caps.
- **Switzer** for everything else on the page.
- **Open Sans** only where Mirror itself is speaking: verse slides and its window.
- Monospace only for code in the guides.
- No small labels above headings.

## The page

1. **Hero:** the screen, the people and the aisle, then in the dark below them
   the pitch (left) and the reference box (right). On phones the box comes first.
2. **Booth:** Mirror's window, working, above a keyboard with only its keys lit.
   Narrow screens show just the lit keys.
3. **Power cut:** a button that kills the screen, which comes back on the same verse.
4. **Places:** OBS, vMix, ProPresenter, a projector.
5. **Download:** the lit screen fills the view.

One live state (`site/src/scripts/booth.ts`) drives every screen, the window and
the keyboard, by the app's rules: choosing a verse never lifts black. Text is
sized as `mirror-core`'s `layout.rs` does it, and references are read by a port
of `reference.rs`. When those change, change `slide.ts` and `reference.ts` too.

## Motion

- Movement reports a change, as in the app. The floor is still until the screen
  changes, then a ripple runs out and settles. Nothing is drawn in between, so
  there is no background to pause. If frames come late the room is drawn with
  less detail, then without the ripple.
- Slides crossfade in 420 ms. Page sections don't animate in on scroll.
- With `prefers-reduced-motion`, slides cut and the floor stays still. Without
  WebGL2 the room is simply dark, and everything still works.

## Guides

Three columns (guides, text, on this page), losing the last at 75rem and folding
the first into a drawer at 64rem. Text runs to 68 characters.

## Don't

- Don't put reflected text behind words people read: the room is dark by the
  time they start.
- Don't add gradients that aren't a screen, a reflection or the logo.
- Don't put gradient fills on text, or cards around things that don't need them.
- Don't use screenshots of the app; the window on the page is live.
- Don't name NDI on the home page; the guides explain it.
- Don't add a runtime framework to `site/`.
