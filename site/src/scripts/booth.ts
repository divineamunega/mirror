/**
 * Mirror itself, small enough for the page. One live state drives every
 * screen, the window and the keyboard, following the app's own rules: a verse
 * goes live as soon as it's found, and choosing one never lifts black.
 */

import type { BookText } from "../lib/bible";
import { sitePath } from "../lib/paths";
import { startFloor } from "./floor";
import { BOOKS, parseReference, type Reference } from "./reference";
import {
  BLACK_SLIDE,
  emptySlide,
  LOOKS,
  slideElement,
  titleFont,
  TITLE_LOOK,
  verseFont,
  verseSlide,
  type Slide,
} from "./slide";

type Screen = "showing" | "black" | "clear";
type Command =
  | "next"
  | "previous"
  | "black"
  | "clear"
  | "larger"
  | "smaller"
  | "show"
  | `version-${number}`;

const VERSIONS = ["KJV", "ASV", "WEB"];
const HISTORY_LENGTH = 9;
const SIZE = { min: 50, max: 100, step: 10 };

const all = <T extends HTMLElement>(selector: string) =>
  Array.from(document.querySelectorAll<T>(selector));
const one = <T extends HTMLElement>(selector: string) =>
  document.querySelector<T>(selector);

const books = new Map<string, Promise<BookText>>();

function loadBook(version: string, book: number): Promise<BookText> {
  const url = sitePath(`/bible/${version.toLowerCase()}/${book}.json`);
  let text = books.get(url);
  if (!text) {
    text = fetch(url).then((answer) => {
      if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
      return answer.json() as Promise<BookText>;
    });
    text.catch(() => books.delete(url));
    books.set(url, text);
  }
  return text;
}

const live = {
  screen: "showing" as Screen,
  at: { book: 19, chapter: 46, verse: 10 } as Reference,
  version: 0,
  look: 2,
  size: 100,
  reference: true,
};
let chapter: string[] = [];
let history: Reference[] = [{ ...live.at }];
let request = 0;

const name = (at: Reference) => `${BOOKS[at.book - 1]} ${at.chapter}:${at.verse}`;
const same = (a: Reference, b: Reference) =>
  a.book === b.book && a.chapter === b.chapter && a.verse === b.verse;

const hero = one("[data-hero-screen]");
const canvas = one<HTMLCanvasElement>("[data-floor]");
const surface = one("[data-surface]");
const words = one("[data-words]");
const previews = all("[data-screen]");
const list = one("[data-verses]");
const chips = one("[data-history]");
const status = one("[data-status]");
const fields = all<HTMLInputElement>("[data-field]");

let floor: ReturnType<typeof startFloor> = null;

function currentSlide(): Slide {
  const look = LOOKS[live.look];
  if (live.screen === "black") return BLACK_SLIDE;
  if (live.screen === "clear") return emptySlide(look);
  const label = live.reference ? `${name(live.at)} ${VERSIONS[live.version]}` : "";
  return verseSlide(chapter[live.at.verse - 1] ?? "", label, look, live.size);
}

/** Whether slides cut rather than fade. */
const still = matchMedia("(prefers-reduced-motion: reduce)");

/** Puts a slide on a screen over the last one, which goes once it's covered. */
function project(screen: HTMLElement, slide: Slide, fade: boolean) {
  const next = slideElement(slide);
  const old = Array.from(screen.children);
  const fades = fade && !still.matches;
  if (fades) next.classList.add("slide--arriving");
  screen.append(next);
  const tidy = () => {
    for (const child of old) {
      if (child.classList.contains("slide--title")) child.classList.add("is-past");
      else child.remove();
    }
  };
  if (fades) next.addEventListener("animationend", tidy, { once: true });
  else tidy();
}

function drawChapter() {
  if (!list) return;
  const { book, chapter: number, verse } = live.at;
  const key = `${live.version}/${book}/${number}`;
  if (list.dataset.key !== key) {
    list.dataset.key = key;
    list.replaceChildren(
      ...chapter.flatMap((text, i) => {
        if (!text) return [];
        const row = document.createElement("button");
        row.type = "button";
        row.className = "verse";
        row.dataset.verse = String(i + 1);
        const n = document.createElement("span");
        n.className = "verse__number";
        n.textContent = String(i + 1);
        const words = document.createElement("span");
        words.className = "verse__text";
        words.textContent = text;
        row.append(n, words);
        const item = document.createElement("li");
        item.append(row);
        return [item];
      }),
    );
  }
  for (const row of list.querySelectorAll<HTMLElement>(".verse")) {
    const chosen = row.dataset.verse === String(verse);
    row.classList.toggle("is-chosen", chosen);
    row.classList.toggle("is-live", chosen && live.screen === "showing");
    if (chosen) row.setAttribute("aria-current", "true");
    else row.removeAttribute("aria-current");
    // Only the list scrolls, never the page.
    if (chosen) {
      const top = row.offsetTop;
      const bottom = top + row.offsetHeight;
      if (top < list.scrollTop || bottom > list.scrollTop + list.clientHeight) {
        list.scrollTop = top - list.clientHeight / 2 + row.offsetHeight / 2;
      }
    }
  }
}

function drawHistory() {
  chips?.replaceChildren(
    ...history.map((at, i) => {
      const onAir = same(at, live.at) && live.screen === "showing";
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = onAir ? "chip is-live" : "chip";
      chip.dataset.recall = String(i);
      const key = document.createElement("kbd");
      key.textContent = String(i + 1);
      chip.append(key, name(at));
      if (onAir) {
        const tally = document.createElement("b");
        tally.textContent = "LIVE";
        chip.append(tally);
      }
      return chip;
    }),
  );
}

type Reach = "everywhere" | "booth";

/** Redraws from the live state. `booth` leaves the hero's headline up. */
function draw(reach: Reach = "everywhere") {
  const slide = currentSlide();
  const fade = reach === "everywhere";
  for (const screen of previews) project(screen, slide, fade);
  if (hero && fade) {
    project(hero, slide, true);
    floor?.show(slide);
  }
  drawChapter();
  drawHistory();

  document.documentElement.dataset.live = live.screen;
  const word = { showing: "LIVE", black: "BLACK", clear: "CLEAR" }[live.screen];
  const detail = {
    showing: `${name(live.at)} ${VERSIONS[live.version]}`,
    black: `${name(live.at)} is ready`,
    clear: "Background only",
  }[live.screen];
  for (const el of all("[data-tally]")) el.textContent = word;
  for (const el of all("[data-detail]")) el.textContent = detail;
  for (const el of all("[data-chapter]")) {
    el.textContent = `${BOOKS[live.at.book - 1]} ${live.at.chapter}`;
  }
  for (const el of all("[data-version-name]")) el.textContent = VERSIONS[live.version];
  for (const el of all("[data-size-value]")) el.textContent = `${live.size}%`;
  for (const el of all("[data-black-label]")) {
    el.textContent = live.screen === "black" ? "Lift black" : "Black";
  }
  for (const el of all('[data-command="black"]')) {
    el.setAttribute("aria-pressed", String(live.screen === "black"));
  }
  VERSIONS.forEach((_, i) => {
    for (const el of all(`[data-command="version-${i + 1}"]`)) {
      el.setAttribute("aria-pressed", String(i === live.version));
    }
  });
  all("[data-look]").forEach((el) =>
    el.setAttribute("aria-pressed", String(Number(el.dataset.look) === live.look)),
  );
  const size = one<HTMLInputElement>("[data-size]");
  if (size) size.value = String(live.size);
  if (status && fade) {
    status.textContent =
      live.screen === "showing"
        ? `On screen: ${detail}. ${chapter[live.at.verse - 1]}`
        : `Screen ${word.toLowerCase()}. ${detail}.`;
  }
}

function complain(message: string) {
  for (const el of all("[data-problem]")) el.textContent = message;
}

/** Finds a verse and puts it live. Returns whether it was there. */
async function goTo(
  wanted: { book: number; chapter: number | "last"; verse: number | "last" },
  version = live.version,
): Promise<boolean> {
  const mine = ++request;
  let text: BookText;
  try {
    text = await loadBook(VERSIONS[version], wanted.book);
  } catch {
    if (mine === request) complain("Couldn't load that book. Check your connection.");
    return false;
  }
  // Something newer was asked for while this one loaded.
  if (mine !== request) return false;
  const number = wanted.chapter === "last" ? text.length : wanted.chapter;
  const verses = text[number - 1];
  const title = `${BOOKS[wanted.book - 1]} ${number}`;
  if (!verses) {
    complain(`${title} is not in this Bible`);
    return false;
  }
  const verse = wanted.verse === "last" ? verses.length : wanted.verse;
  if (!verses[verse - 1]) {
    complain(`${title} has ${verses.length} verses`);
    return false;
  }
  complain("");
  live.at = { book: wanted.book, chapter: number, verse };
  live.version = version;
  chapter = verses;
  if (live.screen === "clear") live.screen = "showing";
  draw();
  return true;
}

function remember(at: Reference) {
  history = [{ ...at }, ...history.filter((old) => !same(old, at))].slice(0, HISTORY_LENGTH);
}

async function search(query: string) {
  const wanted = parseReference(query);
  if (typeof wanted === "string") {
    complain(wanted);
    return;
  }
  if (await goTo(wanted)) {
    remember(live.at);
    drawHistory();
  }
}

function step(by: 1 | -1) {
  const { book, chapter: number, verse } = live.at;
  if (chapter[verse - 1 + by]) return goTo({ ...live.at, verse: verse + by });
  if (by < 0) {
    if (number > 1) return goTo({ book, chapter: number - 1, verse: "last" });
    if (book > 1) return goTo({ book: book - 1, chapter: "last", verse: "last" });
    return;
  }
  return loadBook(VERSIONS[live.version], book).then(
    (text) => {
      if (text[number]) return goTo({ book, chapter: number + 1, verse: 1 });
      if (book < BOOKS.length) return goTo({ book: book + 1, chapter: 1, verse: 1 });
    },
    () => complain("Couldn't load that book. Check your connection."),
  );
}

function resize(size: number) {
  const next = Math.min(SIZE.max, Math.max(SIZE.min, size));
  if (next === live.size) return;
  live.size = next;
  draw();
}

function run(command: Command) {
  switch (command) {
    case "next":
      return step(1);
    case "previous":
      return step(-1);
    case "black":
      live.screen = live.screen === "black" ? "showing" : "black";
      return draw();
    case "clear":
      if (live.screen !== "showing") return;
      live.screen = "clear";
      return draw();
    case "larger":
      return resize(live.size + SIZE.step);
    case "smaller":
      return resize(live.size - SIZE.step);
    case "show": {
      const field = fields.find((f) => f.closest("[data-window]")) ?? fields[0];
      return search(field?.value || field?.placeholder || "");
    }
    default: {
      const version = Number(command.split("-")[1]) - 1;
      if (VERSIONS[version]) return goTo(live.at, version);
    }
  }
}

/** The command a real key press means, if it's one of Mirror's. */
function commandFor(event: KeyboardEvent): Command | null {
  if (event.altKey) return null;
  if (event.ctrlKey || event.metaKey) {
    const key = event.key.toLowerCase();
    if (key === "b") return "black";
    if (key === "l") return "clear";
    if (key === "=" || key === "+") return "larger";
    if (key === "-") return "smaller";
    if (/^[1-3]$/.test(key)) return `version-${Number(key)}`;
    return null;
  }
  if (event.key === "ArrowDown") return "next";
  if (event.key === "ArrowUp") return "previous";
  return null;
}

function press(command: string) {
  for (const key of all(`.key[data-command="${command}"]`)) {
    key.classList.add("is-down");
    window.setTimeout(() => key.classList.remove("is-down"), 160);
  }
}

function listen() {
  document.addEventListener("click", (event) => {
    const target = event.target instanceof Element ? event.target : null;
    const el = target?.closest<HTMLElement>(
      "[data-command], [data-query], [data-verse], [data-recall], [data-look], [data-reference]",
    );
    if (!el) return;
    const { command, query, verse, recall, look } = el.dataset;
    if (command) void run(command as Command);
    else if (query) {
      for (const field of fields) field.value = query;
      void search(query);
    } else if (verse) void goTo({ ...live.at, verse: Number(verse) });
    else if (recall) {
      const at = history[Number(recall)];
      void goTo(at).then((found) => {
        if (!found) return;
        remember(at);
        drawHistory();
        // The chips were redrawn, so put the keyboard back where it was.
        chips?.querySelector<HTMLElement>(".chip")?.focus({ preventScroll: true });
      });
    } else if (look) {
      live.look = Number(look);
      draw();
    } else {
      live.reference = !live.reference;
      el.setAttribute("aria-checked", String(live.reference));
      draw();
    }
  });

  for (const form of all<HTMLFormElement>("[data-search]")) {
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      const field = form.querySelector<HTMLInputElement>("[data-field]");
      if (!field) return;
      press("show");
      void search(field.value || field.placeholder);
      // The next reference typed replaces this one.
      field.select();
    });
  }

  // Mirror's keys work wherever the keyboard is inside the demo, and leave
  // the rest of the page alone.
  for (const area of all("[data-keys]")) {
    area.addEventListener("keydown", (event) => {
      const target = event.target as HTMLElement;
      if (target instanceof HTMLInputElement && target.type === "range") return;
      const command = commandFor(event);
      if (!command) return;
      event.preventDefault();
      press(command);
      void run(command);
    });
  }

  one<HTMLInputElement>("[data-size]")?.addEventListener("input", (event) => {
    resize(Number((event.target as HTMLInputElement).value));
  });

  const power = one<HTMLButtonElement>("[data-power]");
  const room = one("[data-power-room]");
  const note = one("[data-power-note]");
  power?.addEventListener("click", () => {
    if (!room || !note || room.classList.contains("is-out")) return;
    room.classList.add("is-out");
    power.setAttribute("aria-disabled", "true");
    note.textContent = "The computer is off.";
    window.setTimeout(() => {
      room.classList.remove("is-out");
      power.removeAttribute("aria-disabled");
      note.textContent =
        live.screen === "showing"
          ? `Mirror is open again, on ${name(live.at)}.`
          : `Mirror is open again. The screen is still ${live.screen}.`;
    }, 1900);
  });
}

async function start() {
  listen();
  // Slides are measured, so the fonts have to be here first.
  await Promise.allSettled([
    document.fonts.load(`600 40px ${verseFont()}`),
    document.fonts.load(`700 40px ${titleFont()}`),
  ]);
  if (hero && canvas && surface && words) {
    floor = startFloor(canvas, hero, surface, words, {
      look: TITLE_LOOK,
      lines: ["Bible verses", "on screen, live."],
      size: 0.225,
      reference: hero.dataset.footline ?? "",
      font: "title",
    });
  }
  const mine = request;
  try {
    const text = await loadBook(VERSIONS[live.version], live.at.book);
    // Leave it if the visitor already looked something up.
    if (mine !== request) return;
    chapter = text[live.at.chapter - 1];
    draw("booth");
  } catch {
    // The page still reads without the demo's text.
  }
}

void start();
