//! Reads Bibles stored in OpenLP's sqlite layout (tables `book`, `verse`
//! and `metadata`): the files OpenLP ships, and the ones converted from
//! BibleShow.
//!
//! A library is one or more folders of `<VERSION>.sqlite` files. A file that
//! can't be read is reported and skipped, so one bad file never takes the
//! others down.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use mirror_core::book::Book;
use mirror_core::navigator::{Chapter, ChapterWanted, LookupError, Verse};
use mirror_core::tidy_verse;
use rusqlite::{Connection, OpenFlags, OptionalExtension};

/// The version listed first, when present.
const PREFERRED: &str = "KJV";

/// How a version's text is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Text {
    /// OpenLP's own files keep the KJV's italics and Psalm-title markers.
    Marked,
    /// Converted from BibleShow: already tidy, and brackets are real text.
    Tidy,
}

#[derive(Debug)]
struct Bible {
    version: String,
    text: Text,
    connection: Mutex<Connection>,
}

/// A file that couldn't be opened as a Bible, and why.
#[derive(Debug)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: String,
}

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("can't read the Bibles folder {path}: {source}")]
    Folder {
        path: PathBuf,
        source: std::io::Error,
    },
}

#[derive(Debug, Default)]
pub struct Library {
    bibles: Vec<Bible>,
}

impl Library {
    /// Opens every `*.sqlite` file in `folder`, read-only.
    pub fn open(folder: &Path) -> Result<(Self, Vec<Skipped>), OpenError> {
        let entries = std::fs::read_dir(folder).map_err(|source| OpenError::Folder {
            path: folder.to_owned(),
            source,
        })?;
        let mut paths: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "sqlite"))
            .collect();
        paths.sort();

        let mut bibles = Vec::new();
        let mut skipped = Vec::new();
        for path in paths {
            match open_bible(&path) {
                Ok(bible) => bibles.push(bible),
                Err(reason) => skipped.push(Skipped { path, reason }),
            }
        }
        bibles.sort_by(|a, b| {
            (a.version != PREFERRED, &a.version).cmp(&(b.version != PREFERRED, &b.version))
        });
        Ok((Self { bibles }, skipped))
    }

    /// Opens the Bibles in each folder. When two folders hold the same
    /// version, the earlier folder's wins, so a church's own files can
    /// replace the bundled ones. A folder that can't be read is skipped.
    #[must_use]
    pub fn open_all(folders: &[PathBuf]) -> (Self, Vec<Skipped>) {
        let mut library = Self::default();
        let mut skipped = Vec::new();
        for folder in folders {
            match Self::open(folder) {
                Ok((found, mut problems)) => {
                    skipped.append(&mut problems);
                    for bible in found.bibles {
                        if library
                            .bibles
                            .iter()
                            .all(|kept| kept.version != bible.version)
                        {
                            library.bibles.push(bible);
                        }
                    }
                }
                Err(error) => skipped.push(Skipped {
                    path: folder.clone(),
                    reason: error.to_string(),
                }),
            }
        }
        library.bibles.sort_by(|a, b| {
            (a.version != PREFERRED, &a.version).cmp(&(b.version != PREFERRED, &b.version))
        });
        (library, skipped)
    }

    /// Version names, the preferred one first.
    #[must_use]
    pub fn versions(&self) -> Vec<&str> {
        self.bibles.iter().map(|b| b.version.as_str()).collect()
    }

    /// Reads a chapter. An unknown version falls back to the first one.
    pub fn lookup(
        &self,
        version: &str,
        book: Book,
        wanted: ChapterWanted,
    ) -> Result<Chapter, LookupError> {
        let bible = self
            .bibles
            .iter()
            .find(|b| b.version == version)
            .or_else(|| self.bibles.first())
            .ok_or_else(|| LookupError::Unreadable("no Bibles are installed".to_owned()))?;
        let connection = bible
            .connection
            .lock()
            .map_err(|_| LookupError::Unreadable("the Bible file is busy".to_owned()))?;
        read_chapter(&connection, bible, book, wanted)
    }
}

fn open_bible(path: &Path) -> Result<Bible, String> {
    let version = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .ok_or("no file name")?;
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| e.to_string())?;
    // Fails fast on files that aren't OpenLP Bibles.
    connection
        .query_row(
            "SELECT count(*) FROM verse JOIN book ON book.id = verse.book_id",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| format!("not an OpenLP Bible: {e}"))?;
    let source: Option<String> = connection
        .query_row(
            "SELECT value FROM metadata WHERE key = 'source'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let text = match source.as_deref() {
        Some("bibleshow") => Text::Tidy,
        Some(_) | None => Text::Marked,
    };
    Ok(Bible {
        version,
        text,
        connection: Mutex::new(connection),
    })
}

fn read_chapter(
    connection: &Connection,
    bible: &Bible,
    book: Book,
    wanted: ChapterWanted,
) -> Result<Chapter, LookupError> {
    let unreadable = |e: rusqlite::Error| LookupError::Unreadable(e.to_string());
    let book_id: Option<i64> = connection
        .query_row(
            // Some files also file an Apocrypha book under a canonical number
            // (1 Esdras as Ezra); the canonical book is always the first.
            "SELECT id FROM book WHERE book_reference_id = ?1 ORDER BY id LIMIT 1",
            [book.number()],
            |row| row.get(0),
        )
        .optional()
        .map_err(unreadable)?;
    let Some(book_id) = book_id else {
        return Err(LookupError::NoSuchChapter(book.to_string()));
    };
    let number = match wanted {
        ChapterWanted::Number(number) => number,
        ChapterWanted::Last => connection
            .query_row(
                "SELECT max(chapter) FROM verse WHERE book_id = ?1",
                [book_id],
                |row| row.get::<_, Option<u16>>(0),
            )
            .map_err(unreadable)?
            .ok_or_else(|| LookupError::NoSuchChapter(book.to_string()))?,
    };
    let mut statement = connection
        .prepare_cached(
            "SELECT verse, text FROM verse WHERE book_id = ?1 AND chapter = ?2 ORDER BY verse",
        )
        .map_err(unreadable)?;
    let verses = statement
        .query_map((book_id, number), |row| {
            Ok((row.get::<_, u16>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(unreadable)?
        .map(|row| {
            row.map(|(number, text)| Verse {
                number,
                text: match bible.text {
                    Text::Marked => tidy_verse(&text),
                    Text::Tidy => text,
                },
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(unreadable)?;
    Chapter::new(book, number, bible.version.clone(), verses)
        .ok_or_else(|| LookupError::NoSuchChapter(format!("{book} {number}")))
}
