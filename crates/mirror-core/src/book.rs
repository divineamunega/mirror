use std::fmt;

use serde::{Deserialize, Serialize};

/// The 66 books of the Protestant canon, in order. Index + 1 is the
/// `book_reference_id` used by OpenLP Bible files.
const NAMES: [&str; 66] = [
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

/// A book of the Bible. Only the 66 valid books can exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Book(u8);

impl Book {
    pub const GENESIS: Self = Self(1);
    pub const REVELATION: Self = Self(66);

    /// The book with this 1-based number (Genesis is 1, Revelation is 66).
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        (1..=66).contains(&number).then_some(Self(number))
    }

    #[must_use]
    pub fn number(self) -> u8 {
        self.0
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        NAMES.get(usize::from(self.0 - 1)).copied().unwrap_or("?")
    }

    /// The book after this one, if any.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        Self::from_number(self.0 + 1)
    }

    /// The book before this one, if any.
    #[must_use]
    pub fn previous(self) -> Option<Self> {
        self.0.checked_sub(1).and_then(Self::from_number)
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=66).map(Self)
    }
}

impl fmt::Display for Book {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<Book> for u8 {
    fn from(book: Book) -> Self {
        book.0
    }
}

impl TryFrom<u8> for Book {
    type Error = InvalidBook;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::from_number(number).ok_or(InvalidBook(number))
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{0} is not a book number (1 to 66)")]
pub struct InvalidBook(u8);
