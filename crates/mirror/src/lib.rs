//! The Mirror app, minus its window: the shell that runs the engine against
//! real Bibles and a save file, the frame pacing every output shares, and the
//! supervised NDI output.

pub mod looks;
pub mod output;
pub mod pace;
pub mod shell;
pub mod store;
