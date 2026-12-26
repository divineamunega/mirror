/**
 * One frame of Mirror's output, laid out as mirror-core's layout.rs does it:
 * the largest text that fits, centred, with the reference along the bottom.
 * The page and the reflection both draw from this, so they always agree.
 */

export interface Look {
  name: string;
  top: string;
  bottom: string;
}

/** The app's own backgrounds, from crates/mirror/src/looks.rs. */
export const LOOKS: Look[] = [
  { name: "Black", top: "#000000", bottom: "#000000" },
  { name: "Night", top: "#161e30", bottom: "#04060c" },
  { name: "Deep blue", top: "#142c5c", bottom: "#050c22" },
  { name: "Plum", top: "#3c1640", bottom: "#100616" },
  { name: "Forest", top: "#123426", bottom: "#04100c" },
  { name: "Ember", top: "#541e0e", bottom: "#160804" },
];

/** The opening slide: the page's headline, on the logo's blue. */
export const TITLE_LOOK: Look = { name: "Title", top: "#2d6cf0", bottom: "#2547cf" };

export interface Slide {
  look: Look;
  lines: string[];
  /** Font size as a share of the frame's height. */
  size: number;
  /** The line along the bottom, or nothing. */
  reference: string;
  font: "verse" | "title";
}

const FRAME = { width: 1600, height: 900 };
const MARGIN = { side: 0.05, top: 0.05, bottom: 0.13 };
const LINE_HEIGHT = { verse: 1.3, title: 0.98 };
const MAX_FONT = 0.166;

// The build gives each font family its own name, so ask the page for it.
const fontFamily = (variable: string) =>
  getComputedStyle(document.documentElement).getPropertyValue(variable).trim();
export const verseFont = () => fontFamily("--font-screen");
export const titleFont = () => fontFamily("--font-display");

let ruler: CanvasRenderingContext2D | null = null;

function wrap(text: string, px: number, width: number): string[] | null {
  ruler ??= document.createElement("canvas").getContext("2d");
  if (!ruler) return [text];
  ruler.font = `600 ${px}px ${verseFont()}`;
  const lines: string[] = [];
  let line = "";
  for (const word of text.split(" ")) {
    const longer = line ? `${line} ${word}` : word;
    if (ruler.measureText(longer).width <= width) {
      line = longer;
      continue;
    }
    if (!line || ruler.measureText(word).width > width) return null;
    lines.push(line);
    line = word;
  }
  lines.push(line);
  return lines;
}

/** Lays a verse out at the largest size that fits, times the text size picked. */
export function verseSlide(
  text: string,
  reference: string,
  look: Look,
  percent: number,
): Slide {
  const width = FRAME.width * (1 - 2 * MARGIN.side);
  const height = FRAME.height * (1 - MARGIN.top - MARGIN.bottom);
  let low = 10;
  let high = Math.floor(FRAME.height * MAX_FONT);
  let best = low;
  while (low <= high) {
    const px = Math.floor((low + high) / 2);
    const lines = wrap(text, px, width);
    if (lines && lines.length * px * LINE_HEIGHT.verse <= height) {
      best = px;
      low = px + 1;
    } else {
      high = px - 1;
    }
  }
  // 100% is already the largest that fits, so a smaller size always does.
  const px = Math.round((best * percent) / 100);
  return {
    look,
    lines: wrap(text, px, width) ?? [text],
    size: px / FRAME.height,
    reference,
    font: "verse",
  };
}

export function emptySlide(look: Look): Slide {
  return { look, lines: [], size: 0, reference: "", font: "verse" };
}

export const BLACK_SLIDE = emptySlide(LOOKS[0]);

/** Paints a slide onto a canvas, for the reflection. */
export function paintSlide(ctx: CanvasRenderingContext2D, slide: Slide, alpha: number) {
  const { width, height } = ctx.canvas;
  ctx.globalAlpha = alpha;
  const background = ctx.createLinearGradient(0, 0, 0, height);
  background.addColorStop(0, slide.look.top);
  background.addColorStop(1, slide.look.bottom);
  ctx.fillStyle = background;
  ctx.fillRect(0, 0, width, height);

  ctx.fillStyle = "#fff";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  const px = slide.size * height;
  const title = slide.font === "title";
  ctx.font = title ? `700 ${px}px ${titleFont()}` : `600 ${px}px ${verseFont()}`;
  ctx.letterSpacing = title ? `${-0.03 * px}px` : "0px";
  const step = px * LINE_HEIGHT[slide.font];
  const middle = height * (MARGIN.top + (1 - MARGIN.top - MARGIN.bottom) / 2);
  const first = middle - ((slide.lines.length - 1) * step) / 2;
  slide.lines.forEach((line, i) => ctx.fillText(line, width / 2, first + i * step));

  if (slide.reference) {
    ctx.letterSpacing = "0px";
    ctx.font = `600 ${0.042 * height}px ${verseFont()}`;
    ctx.textBaseline = "alphabetic";
    ctx.globalAlpha = alpha * 0.86;
    ctx.fillText(slide.reference, width / 2, height * 0.955);
  }
  ctx.globalAlpha = 1;
}

/** Builds the same slide as page elements. */
export function slideElement(slide: Slide): HTMLElement {
  const root = document.createElement("div");
  root.className = "slide";
  root.style.setProperty("--top", slide.look.top);
  root.style.setProperty("--bottom", slide.look.bottom);
  root.style.setProperty("--size", String(slide.size * 100));
  const text = document.createElement("p");
  text.className = "slide__text";
  for (const line of slide.lines) {
    const span = document.createElement("span");
    span.textContent = line;
    text.append(span);
  }
  root.append(text);
  if (slide.reference) {
    const reference = document.createElement("p");
    reference.className = "slide__reference";
    reference.textContent = slide.reference;
    root.append(reference);
  }
  return root;
}
