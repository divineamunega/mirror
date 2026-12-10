//! What operators type, and what it must find.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use mirror_core::book::Book;
use mirror_core::reference::{ParseError, Reference};
use proptest::prelude::*;

fn parsed(query: &str) -> (u8, u16, u16) {
    let r = Reference::parse(query).unwrap_or_else(|e| panic!("{query:?} failed: {e}"));
    (r.book().number(), r.chapter(), r.verse())
}

#[test]
fn understands_what_operators_type() {
    let cases = [
        ("jn 3 16", (43, 3, 16)),
        ("John 3:16", (43, 3, 16)),
        ("jn 3.16", (43, 3, 16)),
        ("rev 3 5", (66, 3, 5)),
        ("1jn 2 1", (62, 2, 1)),
        ("1 jn 2:1", (62, 2, 1)),
        ("i john 2 1", (62, 2, 1)),
        ("first john 1", (62, 1, 1)),
        ("3 jn 1 4", (64, 1, 4)),
        ("2 cor 5 17", (47, 5, 17)),
        ("1 sam 17", (9, 17, 1)),
        ("ps 23", (19, 23, 1)),
        ("psalm 91 1", (19, 91, 1)),
        ("gen", (1, 1, 1)),
        ("matt 5 3-12", (40, 5, 3)),
        ("rom 8:28-9:1", (45, 8, 28)),
        ("phlp 4 13", (50, 4, 13)),
        ("song 2 4", (22, 2, 4)),
        ("is 53 5", (23, 53, 5)),
        ("isaiah 9 6", (23, 9, 6)),
        ("jude 24", (65, 24, 1)),
        ("  Heb 11 : 1  ", (58, 11, 1)),
    ];
    for (query, expected) in cases {
        assert_eq!(parsed(query), expected, "{query:?}");
    }
}

#[test]
fn says_why_a_query_failed() {
    assert_eq!(Reference::parse(""), Err(ParseError::NoBook));
    assert_eq!(Reference::parse("316"), Err(ParseError::NoBook));
    assert_eq!(Reference::parse("xyz 3 16"), Err(ParseError::UnknownBook));
    assert_eq!(Reference::parse("jn 0"), Err(ParseError::BadNumbers));
    assert_eq!(Reference::parse("jn 3 16 4"), Err(ParseError::BadNumbers));
}

proptest! {
    /// Typing never crashes the parser, whatever the input.
    #[test]
    fn never_panics(query in "\\PC{0,40}") {
        let _outcome = Reference::parse(&query);
    }

    /// Every book's full name, any chapter and verse, comes back exactly.
    #[test]
    fn full_names_round_trip(number in 1u8..=66, chapter in 1u16..=150, verse in 1u16..=176) {
        let book = Book::from_number(number).unwrap();
        let query = format!("{book} {chapter}:{verse}");
        let r = Reference::parse(&query).unwrap();
        prop_assert_eq!((r.book(), r.chapter(), r.verse()), (book, chapter, verse));
    }

    /// The parser is case-blind.
    #[test]
    fn ignores_case(number in 1u8..=66, chapter in 1u16..=150) {
        let book = Book::from_number(number).unwrap();
        let query = format!("{book} {chapter}");
        prop_assert_eq!(
            Reference::parse(&query.to_uppercase()),
            Reference::parse(&query.to_lowercase())
        );
    }
}
