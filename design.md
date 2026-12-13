---
name: Mirror
description: Put Bible verses on church screens, projectors, and livestreams live.
colors:
  paper: "oklch(15.5% 0.008 250)"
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
  stage: "24px"
  close: "28px"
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
  button-light:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
    rounded: "{rounded.inner}"
    height: "52px"
    padding: "0 24px"
  button-secondary:
    backgroundColor: "oklch(12% 0.014 256 / 0.62)"
    textColor: "{colors.ink}"
    rounded: "{rounded.inner}"
    height: "52px"
    padding: "0 24px"
  nav-action:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
    rounded: "{rounded.key}"
    height: "40px"
    padding: "0 16px"
  simulator-stage:
    backgroundColor: "oklch(12.5% 0.012 254 / 0.88)"
    textColor: "{colors.ink}"
    rounded: "{rounded.stage}"
    padding: "24px"
  keycap:
    backgroundColor: "{colors.paper-elevated}"
    textColor: "{colors.ink}"
    rounded: "{rounded.inner}"
    padding: "8px 16px"
---

# Design System: Mirror

## Overview

**Creative North Star: "The Shimmering Stage"**

Mirror's web visual system is drawn straight from the app icon (`site/public/icon.svg`): a dark obsidian tile (`#0C0F11`) split across an indigo surface line (`#5B6CF0`) where a sapphire-to-violet M reflects into luminous cyan and lavender. High-energy atmospheric moments—the full-bleed hero and the closing download card—bathe the obsidian stage in a zero-React WebGL2 liquid-silk Grainient shader strictly within the logo's own spectrum, then drop cleanly back into quiet dark obsidian for reading, setup guides, and tool lists.

Every piece of copy stays plain, direct, and human. The landing page never leads with broadcast acronyms or software internals; technical setup lives inside `/guides/*`.

**Key Characteristics:**
- Dark obsidian ground read straight off the app icon tile (`#0C0F11`), paired with a full-bleed WebGL2 Grainient shimmer in the logo's blue, indigo, violet, cyan, and lavender.
- Expressive, warm-edged display typography in Bricolage Grotesque paired with crisp Switzer UI copy.
- Stacked hero composition: centered headline and download actions over a wide, interactive simulator stage directly underneath.
- The logo's horizontal indigo surface line divides live output frames from booth controls and separates guide headers from prose.
- High-contrast white primary actions over shimmering WebGL surfaces so buttons never compete with the blue/violet backdrop.

## Colors

Every hue on the site is sampled directly from `site/public/icon.svg` and stepped in OKLCH so dark surfaces stay cool-tinted rather than neutral gray.

### Primary
- **Logo Blue** (`logo-blue`, `#4A8DF7`): Interactive hover borders, active underline accents, text selection wash, and mid-ramp field color inside the Grainient shader.
- **Crisp Foreground White** (`ink`, `#FFFFFF`-tinted): Display headings, primary button fill over shimmering surfaces, and active tab text.

### Secondary
- **Reflection Cyan** (`logo-cyan`, `#62CBE6`): Live "Showing" state tally, active simulator keycaps, keyboard focus rings, and link hover states.
- **Surface Indigo** (`surface-indigo`, `#5B6CF0`): The horizontal surface line (`2px` fading to transparent at both ends) separating screen output from controls and marking guide headers.

### Tertiary
- **Logo Violet** (`logo-violet`, `#8B5CF6`): Reserved exclusively for the Grainient WebGL2 backdrop in the hero and closing card.
- **Reflection Lavender** (`logo-lavender`, `#C3A8F7`): "Clear" screen state tally, inline simulator hints, and upper-end highlight inside the closing Grainient ramp.

### Neutral
- **Logo Obsidian** (`paper`, `#0C0F11`): Root document background and button ink on crisp white primary actions.
- **Elevated Obsidian** (`paper-elevated`): Alternate section bands (compatibility rows), keycap fill, and guide callout blocks.
- **Interactive Obsidian** (`paper-interactive`): Active segmented tabs, code badges, and search submit controls.
- **Secondary Ink & Muted Ink** (`ink-secondary`, `ink-muted`): Body prose, captions, and metadata, cool-tinted toward hue 262–264 for comfortable WCAG AA+ contrast in dim rooms.

### Named Rules
**The Logo-Only Spectrum Rule.** Never introduce warm accents, emerald greens, or off-palette neons. Every visible color comes from `site/public/icon.svg` or its cool obsidian neutral ramp.
**The White-On-Shimmer Rule.** Over full-bleed Grainient surfaces, primary actions use crisp white fill (`ink`) with obsidian text (`paper`) rather than blue-on-blue fills.

## Typography

**Display Font:** Bricolage Grotesque (variable optical size `12..96`, weights `500..800`, loaded from Google Fonts)
**Body Font:** Switzer (`400`, `500`, `600`, loaded from Fontshare)
**Mono Font:** System monospace stack (`ui-monospace`, `SFMono-Regular`, `Menlo`, `Consolas`, `monospace`) — reserved strictly for typed Bible references, keyboard shortcut keycaps, and code blocks inside setup guides.

**Character:** Bricolage Grotesque brings warm, sculptural neo-grotesque personality with optical sizing enabled on headings, balanced by Switzer's clean, restrained geometry for UI controls and documentation prose.

### Hierarchy
- **Display** (`700`, `clamp(2.875rem, 5.2vw + 0.85rem, 5.25rem)`, `1.01`, `opsz: 96`, `-0.03em`): Landing hero headline only.
- **Section** (`700`, `clamp(2rem, 2.7vw + 0.9rem, 3.35rem)`, `1.04`, `-0.028em`): Section headings (`h2`), balanced to `22ch`.
- **Title** (`700`, `1.953rem`, `1.15`, `-0.02em`): Receiver rows and subsection headings (`h3`).
- **Lead** (`400`, `clamp(1.0625rem, 0.45vw + 0.95rem, 1.3125rem)`, `1.48`): Hero and section lead sentences (`38–44ch`).
- **Body** (`400`, `1rem`, `1.6`): Prose and guide content, capped at `65–68ch`.
- **Label** (`500`, `0.875rem`, `1.4`): Nav links, segmented tabs, and platform links.

### Named Rules
**The No-Eyebrow Rule.** Never place small tracked kickers or pill badges above headings. Let the heading open the section directly.

## Layout

Single centered container (`max-width: 1360px`) with responsive gutters (`48px` desktop, `28px` at `<=64rem`, `18px` at `<=40rem`) and generous section cadence (`136px` desktop, `96px` tablet, `72px` mobile).

- **Hero:** Full-bleed Grainient backdrop starting cleanly at `y = 0` (navbar hidden until scroll past `64px`) and dissolving cleanly into `#0C0F11` at the base. Centered Mirror brand mark, hero copy, and download controls stacked directly above the wide interactive vector simulator (`max-width: 1120px`).
- **Editorial sections:** `5fr / 7fr` sticky-head compatibility rows and asymmetric `7fr / 5fr` shortcut headers.
- **Shortcuts:** Five-column horizontal keycap strip (`3` columns tablet, `2` columns phone).
- **Guides:** Three-column documentation shell (`13rem` sidebar, `46rem` reading column, `13rem` TOC), collapsing TOC at `<=75rem` and folding sidebar into a `<details>` drawer at `<=64rem`.

## Elevation & Depth

Surfaces stay flat and tonal at rest; elevation is reserved for the floating interactive simulator stage and the closing shimmer card.

### Shadow Vocabulary
- **Stage elevation** (`box-shadow: inset 0 1px 0 oklch(100% 0 0 / 0.14), 0 36px 90px -28px oklch(4% 0.02 262 / 0.88)`): Grounds the hero simulator and closing card over the shimmering backdrop with a hairline top catch instead of an outer stroke.
- **Brand mark shadow** (`box-shadow: 0 24px 56px -16px oklch(4% 0.02 262 / 0.85)`): Separates the logo icon cleanly over the closing Grainient shimmer.

## Shapes

Generous architectural radii scale cleanly with container mass: `28px` closing card, `24px` hero simulator chassis, `16px` app frame, `10px` primary buttons and inner controls, `8px` nav buttons and keycaps, and `999px` pill exclusively for the small `Pause background` control and live status dots.

## Components

### Buttons
- **Primary (Light):** Solid crisp white fill (`ink`), obsidian ink (`paper`), `52px` tall, `10px` radius, Switzer `600`, subtle darkening on hover and `1px` downward press.
- **Secondary:** Translucent obsidian fill (`oklch(12% 0.014 256 / 0.62)`) with `12px` backdrop blur, `1px` translucent white stroke (`0.2` -> `0.42` on hover), white text.

### Interactive Booth Simulator
- **Chassis:** Wide (`1120px` max) frosted dark obsidian enclosure (`24px` radius) rendered entirely in crisp live HTML/CSS vector UI (zero static bitmap screenshots). Houses the live status tally (`Showing` cyan / `Black` muted / `Clear` lavender), `On screen` / `In the app` view switcher, 16:9 crossfading live projected verse screen with five harmonious background themes, interactive booth workspace (clickable chapter verse rows, live mini preview, Black/Clear controls, live Text size slider, Background swatch picker, Reference visibility switch), indigo surface line, working Bible reference search bar with `Enter` submit, and six calibrated cue buttons (`ps 46 10`, `jn 3 16`, `Down`, `jn 1 5`, `Ctrl B`, `Ctrl L`).

### Grainient Backdrop (`site/src/components/Grainient.astro`)
- **Implementation:** Zero-React WebGL2 port of React Bits' Grainient (two-pass domain-warped OKLab silk gradient + 24fps luma-weighted film grain + gentle pointer stir physics). Pauses off-screen (`IntersectionObserver`), on hidden tabs, via the visible `Pause background` toggle, and renders a single crisp static frame under `prefers-reduced-motion`.

### Mechanical Keycaps
- **Style:** `60px` minimum height, `10px` radius, `1px` stroke with a `4px` bottom key bevel, Bricolage Grotesque `700`, lifting `-2px` with cyan border and label on hover.

### Navigation
- **Header:** On the home page, completely hidden at scroll top (`opacity: 0`, `translateY(-100%)`) so the full-bleed shimmering hero opens cleanly from `y = 0` with the centered Mirror brand mark; glides smoothly into a fixed `72px` frosted obsidian bar (`oklch(11.5% 0.01 252 / 0.92)`) once scrolled past `64px` or when focused by keyboard. On `/guides/*`, stays sticky and visible immediately.

## Do's and Don'ts

### Do:
- **Do** keep every color inside `site/public/icon.svg`'s palette and its cool obsidian neutral steps.
- **Do** keep the interactive demo stacked directly underneath centered hero copy rather than cramped in a side-by-side column.
- **Do** write landing-page copy in plain, human church-booth language; keep protocol names and technical steps inside `/guides/*`.
- **Do** preserve `prefers-reduced-motion` static fallback and the visible `Pause background` toggle on WebGL surfaces.

### Don't:
- **Don't** add eyebrow kickers, health status strips, Bible-version counters, raw static desktop PNG screenshots, or technical spec badges (`1920 × 1080`, `NDI`, `1080p`) to the landing page.
- **Don't** put gradient fills on text or combine a thick outer border with a heavy drop shadow.
- **Don't** import React or runtime frameworks into `site/` when a zero-dependency WebGL2 island or plain script handles the interaction.
