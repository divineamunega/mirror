//! Runs the engine against the real world: reads chapters from the Bibles,
//! saves what's live and the setup, and hands both to the outputs.

use mirror_bible::Library;
use mirror_core::display::DisplayEffect;
use mirror_core::engine::{Engine, Input, Output};
use mirror_core::live::Live;
use mirror_core::setup::Setup;

use crate::store::{SaveError, Saved, Store};

/// What the shell hands the outputs.
#[derive(Clone, Copy, Debug)]
pub enum Outgoing<'a> {
    /// A newly published snapshot.
    Live(&'a Live),
    /// A change to which outputs are on, or to the Display's monitor.
    Setup(&'a Setup),
    /// Show the Display on a monitor, or take it away.
    Display(&'a DisplayEffect),
}

/// Gets everything for the outputs, in order, on the window's thread.
pub type ToOutputs = Box<dyn FnMut(Outgoing<'_>)>;

pub struct Shell {
    engine: Engine,
    library: Library,
    store: Store,
    saved: Saved,
    save_error: Option<SaveError>,
    outputs: ToOutputs,
}

impl std::fmt::Debug for Shell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shell")
            .field("engine", &self.engine)
            .field("store", &self.store)
            .finish_non_exhaustive()
    }
}

impl Shell {
    /// Comes back showing whatever was live when Mirror last stopped, with
    /// the same setup. The outputs are started with [`Shell::engine`]'s.
    #[must_use]
    pub fn new(library: Library, store: Store, outputs: ToOutputs) -> Self {
        let saved = store.load();
        let versions = library.versions();
        let version = saved
            .version
            .as_deref()
            .filter(|version| versions.contains(version))
            .or_else(|| versions.first().copied())
            .unwrap_or_default()
            .to_owned();
        Self {
            engine: Engine::new(
                saved.live.clone(),
                saved.setup.clone(),
                saved.history.clone(),
                version,
            ),
            library,
            store,
            saved,
            save_error: None,
            outputs,
        }
    }

    #[must_use]
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    #[must_use]
    pub fn library(&self) -> &Library {
        &self.library
    }

    /// Why the last save failed, until one succeeds.
    #[must_use]
    pub fn save_error(&self) -> Option<&SaveError> {
        self.save_error.as_ref()
    }

    pub fn handle(&mut self, input: Input) {
        let mut pending = vec![input];
        while let Some(input) = pending.pop() {
            let (engine, outputs) = self.engine.clone().step(input);
            self.engine = engine;
            for output in outputs {
                match output {
                    // Reading a chapter takes a few milliseconds, so it's done
                    // in line; the engine still matches the reply to its request.
                    Output::Lookup {
                        request,
                        version,
                        book,
                        chapter,
                    } => pending.push(Input::Found {
                        request,
                        result: self.library.lookup(&version, book, chapter),
                    }),
                    Output::Publish(live) => (self.outputs)(Outgoing::Live(&live)),
                    Output::Setup(setup) => (self.outputs)(Outgoing::Setup(&setup)),
                    Output::Display(effect) => (self.outputs)(Outgoing::Display(&effect)),
                }
            }
        }
        self.save();
    }

    fn save(&mut self) {
        let now = Saved {
            live: self.engine.live().clone(),
            setup: self.engine.setup().clone(),
            version: Some(self.engine.navigator().version().to_owned())
                .filter(|version| !version.is_empty()),
            history: self.engine.history().clone(),
        };
        if now == self.saved && self.save_error.is_none() {
            return;
        }
        match self.store.save(&now) {
            Ok(()) => {
                self.saved = now;
                self.save_error = None;
            }
            Err(error) => {
                tracing::error!(%error, "can't save what's live");
                self.save_error = Some(error);
            }
        }
    }
}
