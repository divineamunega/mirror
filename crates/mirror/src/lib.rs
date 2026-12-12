//! The Mirror app, minus its window: the shell that runs the engine against
//! real Bibles and a save file, the frame pacing every output shares, the
//! supervised NDI output, and the Display's frames.

pub mod display;
pub mod looks;
pub mod output;
pub mod pace;
pub mod shell;
pub mod store;
