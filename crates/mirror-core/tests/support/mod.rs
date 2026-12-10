//! A tiny Bible for driving the machines: real lookup answers without IO.

#![allow(clippy::expect_used, reason = "a test fails by panicking")]

use mirror_core::book::Book;
use mirror_core::navigator::{Chapter, ChapterWanted, LookupError, Verse};

/// (book, chapter, verse count): Genesis 1–2, Exodus 1, John 3, Revelation 22.
const CHAPTERS: &[(u8, u16, u16)] = &[(1, 1, 3), (1, 2, 2), (2, 1, 2), (43, 3, 4), (66, 22, 2)];

pub(crate) fn lookup(
    version: &str,
    book: Book,
    wanted: ChapterWanted,
) -> Result<Chapter, LookupError> {
    let number = match wanted {
        ChapterWanted::Number(n) => n,
        ChapterWanted::Last => CHAPTERS
            .iter()
            .filter(|(b, _, _)| *b == book.number())
            .map(|(_, c, _)| *c)
            .max()
            .ok_or_else(|| LookupError::NoSuchChapter(book.to_string()))?,
    };
    let &(_, _, count) = CHAPTERS
        .iter()
        .find(|(b, c, _)| *b == book.number() && *c == number)
        .ok_or_else(|| LookupError::NoSuchChapter(format!("{book} {number}")))?;
    let verses = (1..=count)
        .map(|v| Verse {
            number: v,
            text: format!("{version} {book} {number}:{v}"),
        })
        .collect();
    Ok(Chapter::new(book, number, version.to_owned(), verses).expect("chapters have verses"))
}
