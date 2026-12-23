/**
 * Reads what the operator types ("jn 3 16", "1 cor 13", "ps 23") the way the
 * app does. A port of crates/mirror-core/src/reference.rs: change them together.
 */

export interface Reference {
  /** 1 to 66. */
  book: number;
  chapter: number;
  verse: number;
}

export const BOOKS = [
  "Genesis",
  "Exodus",
  "Leviticus",
  "Numbers",
  "Deuteronomy",
  "Joshua",
  "Judges",
  "Ruth",
  "1 Samuel",
  "2 Samuel",
  "1 Kings",
  "2 Kings",
  "1 Chronicles",
  "2 Chronicles",
  "Ezra",
  "Nehemiah",
  "Esther",
  "Job",
  "Psalms",
  "Proverbs",
  "Ecclesiastes",
  "Song of Solomon",
  "Isaiah",
  "Jeremiah",
  "Lamentations",
  "Ezekiel",
  "Daniel",
  "Hosea",
  "Joel",
  "Amos",
  "Obadiah",
  "Jonah",
  "Micah",
  "Nahum",
  "Habakkuk",
  "Zephaniah",
  "Haggai",
  "Zechariah",
  "Malachi",
  "Matthew",
  "Mark",
  "Luke",
  "John",
  "Acts",
  "Romans",
  "1 Corinthians",
  "2 Corinthians",
  "Galatians",
  "Ephesians",
  "Philippians",
  "Colossians",
  "1 Thessalonians",
  "2 Thessalonians",
  "1 Timothy",
  "2 Timothy",
  "Titus",
  "Philemon",
  "Hebrews",
  "James",
  "1 Peter",
  "2 Peter",
  "1 John",
  "2 John",
  "3 John",
  "Jude",
  "Revelation",
];

const ALIASES: Record<string, number> = {
  gn: 1,
  ex: 2,
  lv: 3,
  nm: 4,
  dt: 5,
  jos: 6,
  jdg: 7,
  jg: 7,
  rt: 8,
  ezr: 15,
  jb: 18,
  ps: 19,
  psa: 19,
  psalm: 19,
  pr: 20,
  prov: 20,
  ecc: 21,
  qoh: 21,
  song: 22,
  sos: 22,
  songofsongs: 22,
  canticles: 22,
  is: 23,
  jer: 24,
  lam: 25,
  ez: 26,
  eze: 26,
  ezk: 26,
  ezek: 26,
  dn: 27,
  da: 27,
  dan: 27,
  hos: 28,
  jl: 29,
  am: 30,
  ob: 31,
  jon: 32,
  mi: 33,
  na: 34,
  hab: 35,
  zep: 36,
  hag: 37,
  zec: 38,
  mal: 39,
  mt: 40,
  mat: 40,
  mk: 41,
  mr: 41,
  mrk: 41,
  lk: 42,
  luk: 42,
  jn: 43,
  jhn: 43,
  joh: 43,
  ac: 44,
  rm: 45,
  ro: 45,
  rom: 45,
  ga: 48,
  gal: 48,
  eph: 49,
  php: 50,
  phil: 50,
  col: 51,
  tit: 56,
  phm: 57,
  philem: 57,
  heb: 58,
  jas: 59,
  jm: 59,
  jud: 65,
  re: 66,
  rev: 66,
  rv: 66,
  revelations: 66,
};

const NUMBERED: Record<string, number[]> = {
  sa: [9, 10],
  sam: [9, 10],
  sm: [9, 10],
  ki: [11, 12],
  kg: [11, 12],
  kgs: [11, 12],
  ch: [13, 14],
  chr: [13, 14],
  chron: [13, 14],
  co: [46, 47],
  cor: [46, 47],
  th: [52, 53],
  thes: [52, 53],
  thess: [52, 53],
  ti: [54, 55],
  tim: [54, 55],
  tm: [54, 55],
  pe: [60, 61],
  pet: [60, 61],
  pt: [60, 61],
  jn: [62, 63, 64],
  jo: [62, 63, 64],
  joh: [62, 63, 64],
  jhn: [62, 63, 64],
};

const ORDINALS: Record<string, string> = {
  i: "1",
  ii: "2",
  iii: "3",
  first: "1",
  second: "2",
  third: "3",
};

const normalise = (text: string) => text.toLowerCase().replace(/[^a-z0-9]/g, "");
const NAMES = BOOKS.map(normalise);

function inOrder(wanted: string, name: string): boolean {
  let from = 0;
  for (const letter of wanted) {
    const at = name.indexOf(letter, from);
    if (at < 0) return false;
    from = at + 1;
  }
  return true;
}

function byName(wanted: string): number | null {
  const tests: ((name: string) => boolean)[] = [
    (name) => name === wanted,
    (name) => name.startsWith(wanted),
    (name) => name[0] === wanted[0] && inOrder(wanted, name),
  ];
  for (const test of tests) {
    const at = NAMES.findIndex(test);
    if (at >= 0) return at + 1;
  }
  return null;
}

function findBook(typed: string): number | null {
  const text = typed.trim().replace(/^(\S+)\s+(.*)$/, (whole, first: string, rest: string) =>
    Object.hasOwn(ORDINALS, first) ? ORDINALS[first] + rest : whole,
  );
  const wanted = normalise(text);
  if (!wanted) return null;
  if (/^\d/.test(wanted)) {
    const stem = wanted.slice(1);
    const books = Object.hasOwn(NUMBERED, stem) ? NUMBERED[stem] : undefined;
    return books?.[Number(wanted[0]) - 1] ?? byName(wanted);
  }
  return Object.hasOwn(ALIASES, wanted) ? ALIASES[wanted] : byName(wanted);
}

/** The reference typed, or what's wrong with it in the app's words. */
export function parseReference(query: string): Reference | string {
  const parts = query
    .trim()
    .toLowerCase()
    .match(/^([1-3]?\s*[a-z][a-z .]*)(.*)$/);
  if (!parts) return "Type a book, like John 3:16 or Ps 23";
  const book = findBook(parts[1]);
  if (!book) return "No book matches that name";
  const numbers = parts[2].match(
    /^\s*(?:(\d{1,3})(?:[\s:.]+(\d{1,3}))?\s*(?:-\s*\d{1,3}(?:\s*[:.]\s*\d{1,3})?\s*)?)?$/,
  );
  if (!numbers) return "Chapter and verse should look like 3:16 or 3 16";
  const chapter = Number(numbers[1] ?? 1);
  const verse = Number(numbers[2] ?? 1);
  if (chapter < 1 || verse < 1) return "Chapter and verse should look like 3:16 or 3 16";
  return { book, chapter, verse };
}
