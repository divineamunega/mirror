import path from "node:path";
import { BOOKS } from "../scripts/reference";

export const VERSIONS = ["KJV", "ASV", "WEB"] as const;
export type Version = (typeof VERSIONS)[number];

/** A book as the page downloads it: chapters, each a list of verses. */
export type BookText = string[][];

interface Row {
  chapter: number;
  verse: number;
  text: string;
}

// Vite doesn't know every `node:` module, so ask Node itself for this one.
const { DatabaseSync } = process.getBuiltinModule("node:sqlite");

/** Drops the KJV's "[is]" and "<A Psalm>" markers, as `tidy_verse` in mirror-core does. */
function tidy(text: string): string {
  return text.replace(/[[\]<>]/g, "").trim().split(/\s+/).join(" ");
}

/** Reads one book from the Bibles the app ships with. `book` is 1 to 66. */
export function readBook(version: Version, book: number): BookText {
  const file = path.resolve(process.cwd(), "../bibles", `${version}.sqlite`);
  const db = new DatabaseSync(file, { readOnly: true });
  try {
    const rows = db
      .prepare(
        `SELECT chapter, verse, text FROM verse
         WHERE book_id = (SELECT id FROM book WHERE book_reference_id = ? ORDER BY id LIMIT 1)
         ORDER BY chapter, verse`,
      )
      .all(book) as unknown as Row[];
    if (rows.length === 0) {
      throw new Error(`${version} has no ${BOOKS[book - 1]}`);
    }
    const chapters: BookText = [];
    for (const row of rows) {
      const chapter = (chapters[row.chapter - 1] ??= []);
      chapter[row.verse - 1] = tidy(row.text);
    }
    return chapters;
  } finally {
    db.close();
  }
}
