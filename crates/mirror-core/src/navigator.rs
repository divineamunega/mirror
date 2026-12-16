//! Finding verses and moving through them with the arrow keys.
//!
//! Lookups are effects: the shell reads the Bible and reports back with the
//! request's id. A reply for anything but the latest request is ignored, so a
//! slow lookup can never overwrite what the operator chose after it.

use crate::book::Book;
use crate::live::Slide;
use crate::machine::{Named, StateMachine, Transition, edge};
use crate::reference::{ParseError, Reference};

/// A verse's text, as read from a Bible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verse {
    pub number: u16,
    pub text: String,
}

/// A chapter, as read from one Bible version. Never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chapter {
    book: Book,
    number: u16,
    version: String,
    verses: Vec<Verse>,
}

impl Chapter {
    /// Returns `None` for a chapter with no verses.
    #[must_use]
    pub fn new(book: Book, number: u16, version: String, verses: Vec<Verse>) -> Option<Self> {
        (!verses.is_empty()).then_some(Self {
            book,
            number,
            version,
            verses,
        })
    }

    #[must_use]
    pub fn book(&self) -> Book {
        self.book
    }

    #[must_use]
    pub fn number(&self) -> u16 {
        self.number
    }

    #[must_use]
    pub fn verses(&self) -> &[Verse] {
        &self.verses
    }

    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    fn last_index(&self) -> usize {
        self.verses.len().saturating_sub(1)
    }

    /// What goes live when the cursor is on verse `cursor`.
    #[must_use]
    pub fn slide(&self, cursor: usize) -> Option<Slide> {
        let verse = self.verses.get(cursor)?;
        Some(Slide {
            text: verse.text.clone(),
            label: format!(
                "{} {}",
                verse_label(self.book, self.number, verse.number),
                self.version
            ),
        })
    }
}

/// How a slide's reference line names its verse, before the version:
/// "John 3:16".
#[must_use]
pub(crate) fn verse_label(book: Book, chapter: u16, verse: u16) -> String {
    format!("{book} {chapter}:{verse}")
}

/// Which chapter a lookup wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChapterWanted {
    Number(u16),
    /// The book's last chapter, for stepping back across a book boundary.
    Last,
}

/// Identifies a lookup, so late replies can be told apart from current ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct RequestId(pub u64);

/// Why a lookup found nothing.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LookupError {
    #[error("{0} is not in this Bible")]
    NoSuchChapter(String),
    #[error("could not read the Bible: {0}")]
    Unreadable(String),
}

/// Where the cursor lands once a chapter arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Landing {
    Verse(u16),
    First,
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Forward,
    Back,
}

/// Turning past the edge of a chapter takes up to two lookups: the next
/// chapter, then (if the book ended) the neighbouring book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Chapter,
    Book,
}

/// Why a chapter is being looked up: history records only what the operator
/// typed, not the same verse read again in another version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    Typed,
    Reread,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Idle,
    /// The query didn't parse.
    Invalid(ParseError),
    Searching {
        request: RequestId,
        reference: Reference,
        cause: Cause,
    },
    /// The reference parsed but isn't in the Bible.
    Missing(LookupError),
    Ready {
        chapter: Chapter,
        cursor: usize,
    },
    /// Fetching the neighbouring chapter while the current one stays usable.
    Turning {
        chapter: Chapter,
        cursor: usize,
        request: RequestId,
        direction: Direction,
        turn: Turn,
    },
}

/// The operator's search box and verse list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Navigator {
    version: String,
    last_request: RequestId,
    state: State,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavEvent {
    Search(String),
    /// Looks up a history entry again, as if typed.
    Recall(Reference),
    /// Re-reads the current chapter in another version.
    UseVersion(String),
    Next,
    Previous,
    /// The operator clicked a verse in the list.
    Select(usize),
    Found {
        request: RequestId,
        result: Result<Chapter, LookupError>,
    },
}

impl Named for NavEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Search(_) => "search",
            Self::Recall(_) => "recall",
            Self::UseVersion(_) => "use version",
            Self::Next => "next",
            Self::Previous => "previous",
            Self::Select(_) => "select",
            Self::Found { result: Ok(_), .. } => "found",
            Self::Found { result: Err(_), .. } => "not found",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum NavEffect {
    Lookup {
        request: RequestId,
        version: String,
        book: Book,
        chapter: ChapterWanted,
    },
    Present(Slide),
    /// A reference the operator typed was found, for history.
    LookedUp(Reference),
}

/// What the control window shows about the navigator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavView<'a> {
    Idle,
    Invalid(&'a ParseError),
    Searching,
    Missing(&'a LookupError),
    List { chapter: &'a Chapter, cursor: usize },
}

impl Navigator {
    #[must_use]
    pub fn new(version: String) -> Self {
        Self {
            version,
            last_request: RequestId::default(),
            state: State::Idle,
        }
    }

    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    #[must_use]
    pub fn view(&self) -> NavView<'_> {
        match &self.state {
            State::Idle => NavView::Idle,
            State::Invalid(error) => NavView::Invalid(error),
            State::Searching { .. } => NavView::Searching,
            State::Missing(error) => NavView::Missing(error),
            State::Ready { chapter, cursor }
            | State::Turning {
                chapter, cursor, ..
            } => NavView::List {
                chapter,
                cursor: *cursor,
            },
        }
    }

    #[must_use = "the next state replaces this one"]
    pub fn step(mut self, event: NavEvent) -> (Self, Vec<NavEffect>) {
        let state = std::mem::replace(&mut self.state, State::Idle);
        let (state, effects) = match (state, event) {
            (_, NavEvent::Search(query)) => match Reference::parse(&query) {
                Ok(reference) => self.search(reference, Cause::Typed),
                Err(error) => (State::Invalid(error), vec![]),
            },
            (_, NavEvent::Recall(reference)) => self.search(reference, Cause::Typed),
            (State::Ready { chapter, cursor } | State::Turning { chapter, cursor, .. }, NavEvent::UseVersion(version)) => {
                self.version = version;
                let verse = chapter.verses.get(cursor).map_or(1, |v| v.number);
                match Reference::new(chapter.book, chapter.number, verse) {
                    Some(reference) => self.search(reference, Cause::Reread),
                    None => (State::Ready { chapter, cursor }, vec![]),
                }
            }
            (State::Searching { reference, cause, .. }, NavEvent::UseVersion(version)) => {
                self.version = version;
                self.search(reference, cause)
            }
            (state @ (State::Idle | State::Invalid(_) | State::Missing(_)), NavEvent::UseVersion(version)) => {
                self.version = version;
                (state, vec![])
            }
            (State::Ready { chapter, cursor }, NavEvent::Next) => {
                if cursor < chapter.last_index() {
                    present(chapter, cursor + 1)
                } else {
                    let (book, wanted) = (chapter.book, ChapterWanted::Number(chapter.number.saturating_add(1)));
                    self.turn(chapter, cursor, Direction::Forward, Turn::Chapter, book, wanted)
                }
            }
            (State::Ready { chapter, cursor }, NavEvent::Previous) => {
                if cursor > 0 {
                    present(chapter, cursor - 1)
                } else if chapter.number > 1 {
                    let (book, wanted) = (chapter.book, ChapterWanted::Number(chapter.number - 1));
                    self.turn(chapter, cursor, Direction::Back, Turn::Chapter, book, wanted)
                } else {
                    match chapter.book.previous() {
                        Some(book) => self.turn(chapter, cursor, Direction::Back, Turn::Book, book, ChapterWanted::Last),
                        None => (State::Ready { chapter, cursor }, vec![]),
                    }
                }
            }
            (State::Ready { chapter, cursor } | State::Turning { chapter, cursor, .. }, NavEvent::Select(index)) => {
                if index < chapter.verses.len() {
                    present(chapter, index)
                } else {
                    (State::Ready { chapter, cursor }, vec![])
                }
            }
            (State::Searching { request, reference, cause }, NavEvent::Found { request: reply, result }) if reply == request => {
                match result {
                    Ok(chapter) => found(chapter, reference, cause),
                    Err(error) => (State::Missing(error), vec![]),
                }
            }
            (
                State::Turning { chapter, cursor, request, direction, turn },
                NavEvent::Found { request: reply, result },
            ) if reply == request => match (result, direction, turn) {
                (Ok(next), Direction::Forward, Turn::Chapter | Turn::Book) => land(next, Landing::First),
                (Ok(next), Direction::Back, Turn::Chapter | Turn::Book) => land(next, Landing::Last),
                (Err(LookupError::NoSuchChapter(_)), Direction::Forward, Turn::Chapter) => {
                    match chapter.book.next() {
                        Some(book) => self.turn(chapter, cursor, direction, Turn::Book, book, ChapterWanted::Number(1)),
                        None => (State::Ready { chapter, cursor }, vec![]),
                    }
                }
                (Err(LookupError::NoSuchChapter(_)), Direction::Back, Turn::Chapter)
                | (Err(LookupError::NoSuchChapter(_) | LookupError::Unreadable(_)), Direction::Forward | Direction::Back, Turn::Book)
                | (Err(LookupError::Unreadable(_)), Direction::Forward | Direction::Back, Turn::Chapter) => {
                    (State::Ready { chapter, cursor }, vec![])
                }
            },
            // Arrows mean nothing without a chapter, and while turning the
            // lookup already in flight decides where the cursor goes.
            (
                state @ (State::Idle
                | State::Invalid(_)
                | State::Searching { .. }
                | State::Missing(_)
                | State::Turning { .. }),
                NavEvent::Next | NavEvent::Previous,
            )
            | (
                state @ (State::Idle | State::Invalid(_) | State::Searching { .. } | State::Missing(_)),
                NavEvent::Select(_),
            )
            // A reply for an older request, or one nobody is waiting for.
            | (
                state @ (State::Idle
                | State::Invalid(_)
                | State::Searching { .. }
                | State::Missing(_)
                | State::Ready { .. }
                | State::Turning { .. }),
                NavEvent::Found { .. },
            ) => (state, vec![]),
        };
        self.state = state;
        (self, effects)
    }

    fn next_request(&mut self) -> RequestId {
        self.last_request = RequestId(self.last_request.0.saturating_add(1));
        self.last_request
    }

    fn search(&mut self, reference: Reference, cause: Cause) -> (State, Vec<NavEffect>) {
        let request = self.next_request();
        let effect = NavEffect::Lookup {
            request,
            version: self.version.clone(),
            book: reference.book(),
            chapter: ChapterWanted::Number(reference.chapter()),
        };
        (
            State::Searching {
                request,
                reference,
                cause,
            },
            vec![effect],
        )
    }

    fn turn(
        &mut self,
        chapter: Chapter,
        cursor: usize,
        direction: Direction,
        turn: Turn,
        book: Book,
        wanted: ChapterWanted,
    ) -> (State, Vec<NavEffect>) {
        let request = self.next_request();
        let effect = NavEffect::Lookup {
            request,
            version: self.version.clone(),
            book,
            chapter: wanted,
        };
        let state = State::Turning {
            chapter,
            cursor,
            request,
            direction,
            turn,
        };
        (state, vec![effect])
    }
}

fn present(chapter: Chapter, cursor: usize) -> (State, Vec<NavEffect>) {
    let effects = chapter
        .slide(cursor)
        .map(NavEffect::Present)
        .into_iter()
        .collect();
    (State::Ready { chapter, cursor }, effects)
}

/// The chapter a search asked for arrived. History hears of it only if the
/// operator typed the reference and its verse is there.
fn found(chapter: Chapter, reference: Reference, cause: Cause) -> (State, Vec<NavEffect>) {
    let (state, mut effects) = land(chapter, Landing::Verse(reference.verse()));
    if let (State::Ready { .. }, Cause::Typed) = (&state, cause) {
        effects.push(NavEffect::LookedUp(reference));
    }
    (state, effects)
}

fn land(chapter: Chapter, landing: Landing) -> (State, Vec<NavEffect>) {
    let cursor = match landing {
        Landing::First => 0,
        Landing::Last => chapter.last_index(),
        Landing::Verse(number) => {
            let Some(index) = chapter.verses.iter().position(|v| v.number == number) else {
                let missing = format!("{} {}:{number}", chapter.book, chapter.number);
                return (State::Missing(LookupError::NoSuchChapter(missing)), vec![]);
            };
            index
        }
    };
    present(chapter, cursor)
}

impl StateMachine for Navigator {
    const NAME: &'static str = "Navigator";
    const PURPOSE: &'static str =
        "The search box and verse list. Only the latest lookup's reply is ever used.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("idle", "search", "searching"),
        edge("idle", "search", "invalid"),
        edge("idle", "recall", "searching"),
        edge("idle", "use version", "idle"),
        edge("invalid", "use version", "invalid"),
        edge("missing", "use version", "missing"),
        edge("invalid", "search", "searching"),
        edge("invalid", "search", "invalid"),
        edge("invalid", "recall", "searching"),
        edge("missing", "search", "searching"),
        edge("missing", "search", "invalid"),
        edge("missing", "recall", "searching"),
        edge("searching", "search", "searching"),
        edge("searching", "search", "invalid"),
        edge("searching", "recall", "searching"),
        edge("searching", "use version", "searching"),
        edge("searching", "found", "ready"),
        edge("searching", "found", "missing"),
        edge("searching", "not found", "missing"),
        edge("ready", "search", "searching"),
        edge("ready", "search", "invalid"),
        edge("ready", "recall", "searching"),
        edge("ready", "use version", "searching"),
        edge("ready", "next", "ready"),
        edge("ready", "next", "turning"),
        edge("ready", "previous", "ready"),
        edge("ready", "previous", "turning"),
        edge("ready", "select", "ready"),
        edge("turning", "search", "searching"),
        edge("turning", "search", "invalid"),
        edge("turning", "recall", "searching"),
        edge("turning", "use version", "searching"),
        edge("turning", "select", "ready"),
        edge("turning", "found", "ready"),
        edge("turning", "not found", "turning"),
        edge("turning", "not found", "ready"),
    ];
    type Event = NavEvent;

    fn state_name(&self) -> &'static str {
        match self.state {
            State::Idle => "idle",
            State::Invalid(_) => "invalid",
            State::Searching { .. } => "searching",
            State::Missing(_) => "missing",
            State::Ready { .. } => "ready",
            State::Turning { .. } => "turning",
        }
    }
}
