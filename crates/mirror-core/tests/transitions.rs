//! Every machine's transition table matches what its `step` really does.
//!
//! Each test explores the machine from its start through many events,
//! records every transition that changes something, and checks the set
//! against the machine's `TRANSITIONS` both ways: nothing undocumented
//! happens, and nothing documented is unreachable.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

mod support;

use std::collections::{BTreeSet, VecDeque};
use std::fmt::Debug;

use mirror_core::display::{Display, DisplayEvent, Monitor, MonitorId, Monitors};
use mirror_core::fade::{Fade, FadeEvent};
use mirror_core::history::{History, HistoryEvent};
use mirror_core::link::{Link, LinkEvent};
use mirror_core::live::{Background, Command, Live, Look, ReferenceLine, Rgb, Slide};
use mirror_core::machine::{Millis, Named, StateMachine};
use mirror_core::navigator::{LookupError, NavEffect, NavEvent, Navigator, RequestId};
use mirror_core::output_size::{FrameSize, OutputSize, SizeEvent};
use mirror_core::reference::Reference;
use mirror_core::setup::{Setup, SetupEvent, Switch};

type Edge = (&'static str, &'static str, &'static str);

/// Breadth-first exploration. `C` is context a state carries for building
/// its next events (the navigator's pending lookups).
fn explore<M, C>(
    start: (M, C),
    events: impl Fn(&M, &C) -> Vec<M::Event>,
    step: impl Fn(M, M::Event) -> (M, C, usize),
) -> BTreeSet<Edge>
where
    M: StateMachine + Clone + PartialEq + Debug,
    C: Clone,
{
    let mut seen = vec![start.0.clone()];
    let mut queue = VecDeque::from([start]);
    let mut edges = BTreeSet::new();
    while let Some((state, context)) = queue.pop_front() {
        for event in events(&state, &context) {
            let on = event.name();
            let (next, next_context, effects) = step(state.clone(), event);
            if next == state && effects == 0 {
                continue; // ignored: nothing changed
            }
            edges.insert((state.state_name(), on, next.state_name()));
            if seen.len() < 400 && !seen.contains(&next) {
                seen.push(next.clone());
                queue.push_back((next, next_context));
            }
        }
    }
    edges
}

fn assert_matches_table<M: StateMachine>(observed: &BTreeSet<Edge>) {
    let table: BTreeSet<Edge> = M::TRANSITIONS
        .iter()
        .map(|t| (t.from, t.on, t.to))
        .collect();
    let undocumented: Vec<_> = observed.difference(&table).collect();
    let unreachable: Vec<_> = table.difference(observed).collect();
    assert!(
        undocumented.is_empty(),
        "{}: add to TRANSITIONS: {undocumented:?}",
        M::NAME
    );
    assert!(
        unreachable.is_empty(),
        "{}: never happens: {unreachable:?}",
        M::NAME
    );
}

#[test]
fn live_screen() {
    let slide = |text: &str| Slide {
        text: text.to_owned(),
        label: "John 3:16 KJV".to_owned(),
    };
    let warm = Look {
        background: Background::Gradient {
            top: Rgb(40, 20, 10),
            bottom: Rgb::BLACK,
        },
        reference: ReferenceLine::Hidden,
        ..Look::default()
    };
    let observed = explore(
        (Live::default(), ()),
        |_, ()| {
            vec![
                Command::Show(slide("a")),
                Command::Show(slide("b")),
                Command::Clear,
                Command::ToggleBlack,
                Command::Restyle(warm),
                Command::Restyle(Look::default()),
                Command::Resize(SizeEvent::Choose(
                    FrameSize::new(mirror_core::layout::Size {
                        width: 1280,
                        height: 720,
                    })
                    .unwrap(),
                )),
            ]
        },
        |live, command| {
            let (next, effect) = live.step(command);
            (next, (), usize::from(effect.is_some()))
        },
    );
    assert_matches_table::<Live>(&observed);
}

#[test]
fn navigator() {
    let observed = explore(
        (Navigator::new("KJV".to_owned()), Vec::<NavEffect>::new()),
        |_, pending| {
            let mut events = vec![
                NavEvent::Search("jn 3 2".to_owned()),
                NavEvent::Search("gen 2 2".to_owned()),
                NavEvent::Search("ex 1".to_owned()),
                NavEvent::Search("rev 22 2".to_owned()),
                NavEvent::Search("jn 3 9".to_owned()),
                NavEvent::Search("zzz".to_owned()),
                NavEvent::Search("316".to_owned()),
                NavEvent::Recall(Reference::parse("ps 23").unwrap()),
                NavEvent::UseVersion("WEB".to_owned()),
                NavEvent::Next,
                NavEvent::Previous,
                NavEvent::Select(0),
                NavEvent::Select(99),
                NavEvent::Found {
                    request: RequestId(0),
                    result: Err(LookupError::Unreadable("stale".to_owned())),
                },
            ];
            for effect in pending {
                if let NavEffect::Lookup {
                    request,
                    version,
                    book,
                    chapter,
                } = effect
                {
                    let request = *request;
                    let result = support::lookup(version, *book, *chapter);
                    events.push(NavEvent::Found { request, result });
                    events.push(NavEvent::Found {
                        request,
                        result: Err(LookupError::Unreadable("disk".to_owned())),
                    });
                }
            }
            events
        },
        |navigator, event| {
            let (next, effects) = navigator.step(event);
            let count = effects.len();
            (next, effects, count)
        },
    );
    assert_matches_table::<Navigator>(&observed);
}

#[test]
fn output_link() {
    let (start, _) = Link::begin(Switch::On);
    let observed = explore(
        (start, ()),
        |_, ()| {
            vec![
                LinkEvent::Started,
                LinkEvent::Failed {
                    reason: "send failed".to_owned(),
                    now: Millis(1_000),
                },
                LinkEvent::Missing {
                    reason: "NDI runtime not installed".to_owned(),
                },
                LinkEvent::Missing {
                    reason: "NDI runtime too old".to_owned(),
                },
                LinkEvent::Tick(Millis(1_100)),
                LinkEvent::Tick(Millis(60_000)),
                LinkEvent::Retry,
                LinkEvent::SwitchOff,
                LinkEvent::SwitchOn,
            ]
        },
        |link, event| {
            let (next, effect) = link.step(event);
            (next, (), usize::from(effect.is_some()))
        },
    );
    assert_matches_table::<Link>(&observed);
}

#[test]
fn frame_pacing() {
    let (start, _) = Fade::new(Millis(0));
    let observed = explore(
        (start, ()),
        |fade, ()| {
            let at = fade.wake_at();
            vec![
                FadeEvent::Changed(at),
                FadeEvent::Tick(at),
                FadeEvent::Tick(at.plus(1_000)),
                FadeEvent::Tick(Millis(at.0.saturating_sub(1))),
            ]
        },
        |fade, event| {
            let (next, effect) = fade.step(event);
            (next, (), usize::from(effect.is_some()))
        },
    );
    assert_matches_table::<Fade>(&observed);
}

#[test]
fn output_size() {
    let size = |width, height| FrameSize::new(mirror_core::layout::Size { width, height }).unwrap();
    let observed = explore(
        (OutputSize::default(), ()),
        |_, ()| {
            vec![
                SizeEvent::MonitorFound(size(1366, 768)),
                SizeEvent::MonitorFound(size(1920, 1080)),
                SizeEvent::Choose(size(1280, 720)),
                SizeEvent::Choose(size(2560, 1440)),
                SizeEvent::MatchMonitor(size(1366, 768)),
            ]
        },
        |output, event| (output.step(event), (), 0),
    );
    assert_matches_table::<OutputSize>(&observed);
}

#[test]
fn setup() {
    let observed = explore(
        (Setup::default(), ()),
        |_, ()| {
            vec![
                SetupEvent::SwitchNdi(Switch::Off),
                SetupEvent::SwitchNdi(Switch::On),
                SetupEvent::SwitchDisplay(Switch::On),
                SetupEvent::SwitchDisplay(Switch::Off),
                SetupEvent::ChooseMonitor(id("HDMI-1", 1920)),
                SetupEvent::ChooseMonitor(id("DP-2", 3840)),
            ]
        },
        |setup, event| (setup.step(event), (), 0),
    );
    assert_matches_table::<Setup>(&observed);
}

fn id(name: &str, x: i32) -> MonitorId {
    MonitorId {
        name: name.to_owned(),
        x,
        y: 0,
    }
}

#[test]
fn display() {
    let monitor = |name: &str, x: i32, width: u32| Monitor {
        id: id(name, x),
        size: mirror_core::layout::Size {
            width,
            height: 1080,
        },
    };
    let laptop = monitor("eDP-1", 0, 1920);
    let projector = monitor("HDMI-1", 1920, 1920);
    // The same projector, moved to the other side and set to a lower resolution.
    let moved = monitor("HDMI-1", -1280, 1280);
    let stage = monitor("DP-2", 3840, 1920);
    let seen = |all: &[&Monitor], operator: Option<&Monitor>| {
        DisplayEvent::Monitors(Monitors {
            all: all.iter().map(|monitor| (*monitor).clone()).collect(),
            operator: operator.map(|monitor| monitor.id.clone()),
        })
    };
    let observed = explore(
        (Display::new(Switch::Off, None), ()),
        |_, ()| {
            vec![
                DisplayEvent::Switch(Switch::On),
                DisplayEvent::Switch(Switch::Off),
                DisplayEvent::Choose(projector.id.clone()),
                DisplayEvent::Choose(stage.id.clone()),
                DisplayEvent::Choose(laptop.id.clone()),
                DisplayEvent::Choose(id("DP-3", 5760)),
                seen(&[&laptop], Some(&laptop)),
                seen(&[&laptop, &projector], Some(&laptop)),
                seen(&[&laptop, &projector, &stage], Some(&laptop)),
                // The operator dragged Mirror's window onto the projector.
                seen(&[&laptop, &projector], Some(&projector)),
                seen(&[&laptop, &moved], Some(&laptop)),
                // Mirror can't tell which monitor its window is on.
                seen(&[&laptop, &projector], None),
            ]
        },
        |display, event| {
            let (next, effect) = display.step(event);
            (next, (), usize::from(effect.is_some()))
        },
    );
    assert_matches_table::<Display>(&observed);
}

#[test]
fn history() {
    let looked_up: Vec<Reference> = [
        "jn 3 16", "ps 23", "gen 1", "rom 8 28", "1 cor 13", "is 53 5", "mt 5 3", "heb 11 1",
        "rev 22", "ex 20 3",
    ]
    .iter()
    .map(|query| Reference::parse(query).unwrap())
    .collect();
    // A new reference, or the oldest again: enough to fill history and
    // overflow it, without exploring every order.
    let observed = explore(
        (History::default(), ()),
        |history, ()| {
            let entries = history.entries();
            let new = looked_up
                .iter()
                .find(|reference| !entries.contains(reference));
            new.into_iter()
                .chain(entries.last())
                .map(|reference| HistoryEvent::Record(*reference))
                .chain([HistoryEvent::Clear])
                .collect()
        },
        |history, event| (history.step(event), (), 0),
    );
    assert_matches_table::<History>(&observed);
}
