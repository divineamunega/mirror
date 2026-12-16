//! Turning what the operator types ("jn 3 16", "1jn 2 1", "ps 23") into a
//! verse reference. Ported from the Python Bible Projector, which this
//! replaces, so the operator's muscle memory keeps working.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::book::Book;

/// A verse to start from. Chapters and verses are 1-based and never zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Reference {
    book: Book,
    chapter: u16,
    verse: u16,
    /// Whether the operator named a verse, or just the chapter ("ps 23").
    #[serde(default)]
    scope: Scope,
}

/// How much of a reference the operator typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// "jn 3 16": shown as "John 3:16".
    #[default]
    Verse,
    /// "ps 23" or "gen": starts at verse 1, shown as "Psalms 23".
    Chapter,
}

impl Reference {
    #[must_use]
    pub fn new(book: Book, chapter: u16, verse: u16) -> Option<Self> {
        (chapter >= 1 && verse >= 1).then_some(Self {
            book,
            chapter,
            verse,
            scope: Scope::Verse,
        })
    }

    /// The first verse of a chapter, named as the chapter.
    #[must_use]
    pub fn chapter_start(book: Book, chapter: u16) -> Option<Self> {
        Self::new(book, chapter, 1).map(|reference| Self {
            scope: Scope::Chapter,
            ..reference
        })
    }

    #[must_use]
    pub fn book(self) -> Book {
        self.book
    }

    #[must_use]
    pub fn chapter(self) -> u16 {
        self.chapter
    }

    #[must_use]
    pub fn verse(self) -> u16 {
        self.verse
    }

    #[must_use]
    pub fn scope(self) -> Scope {
        self.scope
    }

    /// Parses an operator's query. A bare book or chapter starts at its first verse.
    pub fn parse(query: &str) -> Result<Self, ParseError> {
        let lower = query.trim().to_lowercase();
        let (book_text, numbers) = split_book(&lower).ok_or(ParseError::NoBook)?;
        let book = find_book(book_text).ok_or(ParseError::UnknownBook)?;
        let (chapter, verse) = parse_numbers(numbers).ok_or(ParseError::BadNumbers)?;
        match verse {
            Some(verse) => Self::new(book, chapter, verse),
            None => Self::chapter_start(book, chapter),
        }
        .ok_or(ParseError::BadNumbers)
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.scope {
            Scope::Verse => write!(f, "{} {}:{}", self.book, self.chapter, self.verse),
            Scope::Chapter => write!(f, "{} {}", self.book, self.chapter),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("type a book, e.g. John 3:16 or Ps 23")]
    NoBook,
    #[error("no book matches that name")]
    UnknownBook,
    #[error("chapter and verse should look like 3:16 or 3 16")]
    BadNumbers,
}

/// Splits "1 jn 2:1" into the book part ("1 jn") and the numbers ("2:1").
fn split_book(text: &str) -> Option<(&str, &str)> {
    let digits_at_start = text.chars().take_while(char::is_ascii_digit).count();
    // A leading 1, 2 or 3 belongs to the book ("1jn", "2 cor").
    let name_start = match text.as_bytes().first() {
        Some(b'1'..=b'3') if digits_at_start == 1 => 1,
        Some(b'0'..=b'9') => return None,
        Some(_) | None => 0,
    };
    let after_prefix = text.get(name_start..)?;
    let first_letter = after_prefix.find(|c: char| !c.is_whitespace())?;
    if !after_prefix
        .get(first_letter..)?
        .starts_with(|c: char| c.is_ascii_lowercase())
    {
        return None;
    }
    let name_end = after_prefix
        .find(|c: char| !(c.is_ascii_lowercase() || c == ' ' || c == '.'))
        .unwrap_or(after_prefix.len());
    let book = text.get(..name_start + name_end)?;
    let numbers = after_prefix.get(name_end..)?;
    Some((book, numbers))
}

/// Parses "", "3", "3:16", "3 16", "3.16" and ranges such as "3:16-18" or
/// "3:16-4:2". Only the start matters: the operator moves on with the arrows.
/// The verse is `None` when only a chapter was typed.
fn parse_numbers(text: &str) -> Option<(u16, Option<u16>)> {
    let start = text.split('-').next()?.trim();
    if text.matches('-').count() > 1 {
        return None;
    }
    if let Some(end) = text.split('-').nth(1) {
        let parts = end.split([':', '.']).map(str::trim).collect::<Vec<_>>();
        if parts.is_empty() || parts.len() > 2 || parts.iter().any(|p| p.parse::<u16>().is_err()) {
            return None;
        }
    }
    if start.is_empty() {
        return Some((1, None));
    }
    let mut parts = start
        .split(|c: char| c == ':' || c == '.' || c.is_whitespace())
        .filter(|p| !p.is_empty());
    let chapter = parts.next()?.parse().ok()?;
    let verse = match parts.next() {
        Some(verse) => Some(verse.parse().ok()?),
        None => None,
    };
    parts.next().is_none().then_some((chapter, verse))
}

/// Short forms people type, beyond prefixes of the full names.
const ALIASES: &[(&str, u8)] = &[
    ("gn", 1),
    ("ex", 2),
    ("lv", 3),
    ("nm", 4),
    ("dt", 5),
    ("jos", 6),
    ("jdg", 7),
    ("jg", 7),
    ("rt", 8),
    ("ezr", 15),
    ("jb", 18),
    ("ps", 19),
    ("psa", 19),
    ("psalm", 19),
    ("pr", 20),
    ("prov", 20),
    ("ecc", 21),
    ("qoh", 21),
    ("song", 22),
    ("sos", 22),
    ("songofsongs", 22),
    ("canticles", 22),
    ("is", 23),
    ("jer", 24),
    ("lam", 25),
    ("ez", 26),
    ("eze", 26),
    ("ezk", 26),
    ("ezek", 26),
    ("dn", 27),
    ("da", 27),
    ("dan", 27),
    ("hos", 28),
    ("jl", 29),
    ("am", 30),
    ("ob", 31),
    ("jon", 32),
    ("mi", 33),
    ("na", 34),
    ("hab", 35),
    ("zep", 36),
    ("hag", 37),
    ("zec", 38),
    ("mal", 39),
    ("mt", 40),
    ("mat", 40),
    ("mk", 41),
    ("mr", 41),
    ("mrk", 41),
    ("lk", 42),
    ("luk", 42),
    ("jn", 43),
    ("jhn", 43),
    ("joh", 43),
    ("ac", 44),
    ("rm", 45),
    ("ro", 45),
    ("rom", 45),
    ("ga", 48),
    ("gal", 48),
    ("eph", 49),
    ("php", 50),
    ("phil", 50),
    ("col", 51),
    ("tit", 56),
    ("phm", 57),
    ("philem", 57),
    ("heb", 58),
    ("jas", 59),
    ("jm", 59),
    ("jud", 65),
    ("re", 66),
    ("rev", 66),
    ("rv", 66),
    ("revelations", 66),
];

/// Numbered books by their short stem: "1jn", "2 co", "1 sa", "1 pet".
const NUMBERED: &[(&str, &[u8])] = &[
    ("sa", &[9, 10]),
    ("sam", &[9, 10]),
    ("sm", &[9, 10]),
    ("ki", &[11, 12]),
    ("kg", &[11, 12]),
    ("kgs", &[11, 12]),
    ("ch", &[13, 14]),
    ("chr", &[13, 14]),
    ("chron", &[13, 14]),
    ("co", &[46, 47]),
    ("cor", &[46, 47]),
    ("th", &[52, 53]),
    ("thes", &[52, 53]),
    ("thess", &[52, 53]),
    ("ti", &[54, 55]),
    ("tim", &[54, 55]),
    ("tm", &[54, 55]),
    ("pe", &[60, 61]),
    ("pet", &[60, 61]),
    ("pt", &[60, 61]),
    ("jn", &[62, 63, 64]),
    ("jo", &[62, 63, 64]),
    ("joh", &[62, 63, 64]),
    ("jhn", &[62, 63, 64]),
];

const ORDINALS: &[(&str, &str)] = &[
    ("i", "1"),
    ("ii", "2"),
    ("iii", "3"),
    ("first", "1"),
    ("second", "2"),
    ("third", "3"),
];

fn normalise(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        .collect()
}

/// Finds a book by name, alias, prefix ("gen", "matt") or letters in
/// order ("mtt", "phlp").
fn find_book(text: &str) -> Option<Book> {
    let text = text.trim();
    let text = match text.split_once(char::is_whitespace) {
        Some((first, rest)) => ORDINALS
            .iter()
            .find(|(ordinal, _)| *ordinal == first)
            .map_or_else(|| text.to_owned(), |(_, digit)| format!("{digit}{rest}")),
        None => text.to_owned(),
    };
    let wanted = normalise(&text);
    let mut chars = wanted.chars();
    let first = chars.next()?;

    if let Some(number) = first.to_digit(10) {
        let stem = chars.as_str();
        return NUMBERED
            .iter()
            .find(|(candidate, _)| *candidate == stem)
            .and_then(|(_, books)| books.get(usize::try_from(number).ok()?.checked_sub(1)?))
            .and_then(|&n| Book::from_number(n))
            .or_else(|| by_name(&wanted));
    }
    if let Some(&(_, n)) = ALIASES.iter().find(|(alias, _)| *alias == wanted) {
        return Book::from_number(n);
    }
    by_name(&wanted)
}

fn by_name(wanted: &str) -> Option<Book> {
    let names = Book::all().map(|book| (book, normalise(&book.name().to_lowercase())));
    let names = names.collect::<Vec<_>>();
    names
        .iter()
        .find(|(_, name)| name == wanted)
        .or_else(|| names.iter().find(|(_, name)| name.starts_with(wanted)))
        .or_else(|| {
            names.iter().find(|(_, name)| {
                name.chars().next() == wanted.chars().next() && in_order(wanted, name)
            })
        })
        .map(|&(book, _)| book)
}

/// Whether every letter of `wanted` appears in `name`, in order.
fn in_order(wanted: &str, name: &str) -> bool {
    let mut name = name.chars();
    wanted.chars().all(|c| name.any(|n| n == c))
}
