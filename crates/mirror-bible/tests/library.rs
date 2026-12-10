//! Reading real sqlite files laid out the way OpenLP writes them.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::path::Path;

use mirror_bible::Library;
use mirror_core::book::Book;
use mirror_core::navigator::{ChapterWanted, LookupError};
use rusqlite::Connection;

const SCHEMA: &str = include_str!("fixtures/openlp-schema.sql");

fn write_bible(folder: &Path, version: &str, rows: &str) {
    let connection = Connection::open(folder.join(format!("{version}.sqlite"))).unwrap();
    connection.execute_batch(SCHEMA).unwrap();
    connection.execute_batch(rows).unwrap();
}

fn library() -> (tempfile::TempDir, Library) {
    let folder = tempfile::tempdir().unwrap();
    write_bible(
        folder.path(),
        "AMP",
        include_str!("fixtures/amp-sample.sql"),
    );
    write_bible(
        folder.path(),
        "KJV",
        include_str!("fixtures/kjv-sample.sql"),
    );
    std::fs::write(folder.path().join("broken.sqlite"), b"not a database").unwrap();
    std::fs::write(folder.path().join("notes.txt"), b"ignored").unwrap();
    let (library, skipped) = Library::open(folder.path()).unwrap();
    assert_eq!(
        skipped.len(),
        1,
        "only the broken file is skipped: {skipped:?}"
    );
    assert!(skipped[0].path.ends_with("broken.sqlite"));
    (folder, library)
}

fn john() -> Book {
    Book::from_number(43).unwrap()
}

#[test]
fn lists_versions_with_kjv_first_and_skips_broken_files() {
    let (_folder, library) = library();
    assert_eq!(library.versions(), ["KJV", "AMP"]);
}

#[test]
fn reads_a_chapter_in_verse_order_with_markers_removed() {
    let (_folder, library) = library();
    let chapter = library
        .lookup("KJV", john(), ChapterWanted::Number(3))
        .unwrap();
    let numbers: Vec<u16> = chapter.verses().iter().map(|v| v.number).collect();
    assert_eq!(numbers, [16, 17]);

    let genesis = library
        .lookup("KJV", Book::GENESIS, ChapterWanted::Number(1))
        .unwrap();
    assert_eq!(
        genesis.verses()[1].text,
        "And the earth was without form, and void; and darkness was upon the face of the deep."
    );
    let psalm = library
        .lookup(
            "KJV",
            Book::from_number(19).unwrap(),
            ChapterWanted::Number(23),
        )
        .unwrap();
    assert_eq!(
        psalm.verses()[0].text,
        "A Psalm of David. The LORD is my shepherd; I shall not want."
    );
}

#[test]
fn keeps_brackets_in_versions_converted_from_bibleshow() {
    let (_folder, library) = library();
    let chapter = library
        .lookup("AMP", john(), ChapterWanted::Number(3))
        .unwrap();
    assert_eq!(
        chapter.verses()[0].text,
        "Words [in brackets] stay exactly as written."
    );
}

#[test]
fn finds_a_books_last_chapter_for_stepping_back() {
    let (_folder, library) = library();
    let chapter = library
        .lookup("KJV", Book::GENESIS, ChapterWanted::Last)
        .unwrap();
    assert_eq!(chapter.number(), 2);
}

#[test]
fn reports_missing_chapters_and_books() {
    let (_folder, library) = library();
    let missing_chapter = library.lookup("KJV", john(), ChapterWanted::Number(4));
    assert!(matches!(
        missing_chapter,
        Err(LookupError::NoSuchChapter(_))
    ));
    let missing_book = library.lookup("KJV", Book::REVELATION, ChapterWanted::Number(1));
    assert!(matches!(missing_book, Err(LookupError::NoSuchChapter(_))));
}

#[test]
fn an_unknown_version_falls_back_to_the_first() {
    let (_folder, library) = library();
    let chapter = library
        .lookup("NIV", john(), ChapterWanted::Number(3))
        .unwrap();
    assert_eq!(chapter.verses().len(), 2);
}
