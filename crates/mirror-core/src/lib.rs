//! Mirror's domain, with no IO: verse references, and the state machines
//! that decide what is live. Every machine is a value with a pure `step`
//! function; the shell (the app, server and outputs) carries out the effects.

pub mod book;
pub mod display;
pub mod engine;
pub mod fade;
pub mod history;
pub mod layout;
pub mod link;
pub mod live;
pub mod machine;
pub mod navigator;
pub mod output_size;
pub mod reference;
pub mod setup;

/// Removes the KJV's italics and Psalm-title markers ("[the]", "<Psalm>")
/// and tidies whitespace. Bibles converted from BibleShow are already clean.
#[must_use]
pub fn tidy_verse(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '[' | ']' | '<' | '>'))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
