//! Mirror's checks and generators.
//!
//! - `cargo xtask ci`: everything CI runs, in the order that fails fastest.
//! - `cargo xtask diagrams`: regenerates `docs/state-machines.md`.
//! - `cargo xtask mutants`: mutation testing of the pure core (slow; nightly CI).

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command-line tool reports on the terminal"
)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use mirror_core::display::Display;
use mirror_core::fade::Fade;
use mirror_core::history::History;
use mirror_core::link::Link;
use mirror_core::live::Live;
use mirror_core::machine::StateMachine;
use mirror_core::navigator::Navigator;
use mirror_core::output_size::OutputSize;
use mirror_core::setup::Setup;

const DIAGRAMS: &str = "docs/state-machines.md";

/// Each crate's allowed direct dependencies. A new dependency is a design
/// decision, so it starts here.
const DEPENDENCIES: &[(&str, &[&str])] = &[
    // Pure logic: no IO, no clock, no threads.
    ("mirror-core", &["serde", "thiserror"]),
    ("mirror-bible", &["mirror-core", "rusqlite", "thiserror"]),
    (
        "mirror-render",
        &["cosmic-text", "mirror-core", "thiserror", "tiny-skia"],
    ),
    ("mirror-ndi", &["libloading", "mirror-core", "thiserror"]),
    (
        "mirror",
        &[
            "mirror-bible",
            "mirror-core",
            "mirror-ndi",
            "mirror-render",
            "serde",
            "serde_json",
            "slint",
            "thiserror",
            "tracing",
            "tracing-subscriber",
        ],
    ),
    ("xtask", &["mirror-core", "serde_json"]),
];

/// Things the pure core must never touch: the shell passes time and data in.
const IMPURE: &[&str] = &[
    "std::fs",
    "std::net",
    "std::thread",
    "std::time",
    "std::env",
    "std::process",
    "Instant",
    "SystemTime",
];

/// The only crate allowed to contain `unsafe`: it calls the NDI C library.
/// (The workspace denies `unsafe_code`; this also catches an `allow` of it.)
const UNSAFE_CRATE: &str = "crates/mirror-ndi";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = root();
    let outcome = match args.first().map(String::as_str) {
        Some("ci") => ci(&root),
        Some("diagrams") => write_diagrams(&root),
        Some("mutants") => step(
            "mutants",
            Command::new("cargo").args(["mutants", "--package", "mirror-core", "--in-place"]),
        ),
        _ => Err("usage: cargo xtask <ci | diagrams | mutants>".to_owned()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("\n✗ {error}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_owned)
}

fn ci(root: &Path) -> Result<(), String> {
    let started = Instant::now();
    let cargo = |args: &[&str]| {
        let mut command = Command::new("cargo");
        command.args(args).current_dir(root);
        command
    };
    let tool = |program: &str, args: &[&str]| {
        let mut command = Command::new(program);
        command.args(args).current_dir(root);
        command
    };
    step("format", &mut cargo(&["fmt", "--all", "--check"]))?;
    step("toml format", &mut tool("taplo", &["fmt", "--check"]))?;
    step("spelling", &mut tool("typos", &[]))?;
    check("dependencies are allowed", || allowed_dependencies(root))?;
    check("core is pure", || pure_core(root))?;
    check("unsafe stays in mirror-ndi", || contained_unsafe(root))?;
    check("diagrams are current", || current_diagrams(root))?;
    step(
        "lint",
        &mut cargo(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]),
    )?;
    step(
        "licences and advisories",
        &mut cargo(&["deny", "--locked", "check"]),
    )?;
    // Called directly: some builds of cargo-machete read `cargo machete`'s
    // subcommand name as a folder to scan.
    step("unused dependencies", &mut tool("cargo-machete", &[]))?;
    step(
        "tests",
        &mut cargo(&[
            "nextest",
            "run",
            "--workspace",
            "--locked",
            "--no-fail-fast",
        ]),
    )?;
    println!(
        "\n✓ all checks passed in {:.1}s",
        started.elapsed().as_secs_f32()
    );
    Ok(())
}

fn step(name: &str, command: &mut Command) -> Result<(), String> {
    println!("\n▶ {name}");
    let started = Instant::now();
    let status = command.status().map_err(|error| {
        let program = command.get_program().to_string_lossy().into_owned();
        format!("{name}: can't run {program} ({error}). Install the tools with:\n  cargo binstall cargo-nextest cargo-deny cargo-machete cargo-mutants taplo-cli typos-cli")
    })?;
    if status.success() {
        println!("  {name} ok ({:.1}s)", started.elapsed().as_secs_f32());
        Ok(())
    } else {
        Err(format!("{name} failed"))
    }
}

fn check(name: &str, run: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    println!("\n▶ {name}");
    run().map_err(|error| format!("{name}: {error}"))?;
    println!("  {name} ok");
    Ok(())
}

fn allowed_dependencies(root: &Path) -> Result<(), String> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(root)
        .output()
        .map_err(|error| error.to_string())?;
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    let packages = field(&metadata, "packages")
        .as_array()
        .ok_or("no packages in cargo metadata")?;
    let mut problems = Vec::new();
    for package in packages {
        let name = field(package, "name").as_str().unwrap_or_default();
        let Some((_, allowed)) = DEPENDENCIES
            .iter()
            .find(|(crate_name, _)| *crate_name == name)
        else {
            problems.push(format!("{name} isn't listed in xtask's DEPENDENCIES"));
            continue;
        };
        let dependencies = field(package, "dependencies")
            .as_array()
            .into_iter()
            .flatten();
        for dependency in dependencies {
            let normal = field(dependency, "kind").is_null();
            let dependency = field(dependency, "name").as_str().unwrap_or_default();
            if normal && !allowed.contains(&dependency) {
                problems.push(format!(
                    "{name} depends on {dependency}, which isn't allowed"
                ));
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n  "))
    }
}

/// A JSON object's field, or null when it's missing.
fn field<'a>(value: &'a serde_json::Value, key: &str) -> &'a serde_json::Value {
    value.get(key).unwrap_or(&serde_json::Value::Null)
}

fn pure_core(root: &Path) -> Result<(), String> {
    let mut problems = Vec::new();
    for file in rust_files(&root.join("crates/mirror-core/src"))? {
        let text = std::fs::read_to_string(&file).map_err(|error| error.to_string())?;
        for (number, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            for word in IMPURE.iter().filter(|word| code.contains(*word)) {
                problems.push(format!("{}:{}: uses {word}", file.display(), number + 1));
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n  "))
    }
}

fn contained_unsafe(root: &Path) -> Result<(), String> {
    let mut problems = Vec::new();
    for file in rust_files(&root.join("crates"))? {
        if file.starts_with(root.join(UNSAFE_CRATE)) {
            continue;
        }
        let text = std::fs::read_to_string(&file).map_err(|error| error.to_string())?;
        for (number, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            if ["unsafe {", "unsafe fn", "unsafe impl", "unsafe_code"]
                .iter()
                .any(|pattern| code.contains(pattern))
            {
                problems.push(format!("{}:{}", file.display(), number + 1));
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "unsafe outside {UNSAFE_CRATE}:\n  {}",
            problems.join("\n  ")
        ))
    }
}

fn rust_files(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut pending = vec![folder.to_owned()];
    while let Some(folder) = pending.pop() {
        let entries =
            std::fs::read_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        for entry in entries {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_dir() {
                if !path.ends_with("target") {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn current_diagrams(root: &Path) -> Result<(), String> {
    let written = std::fs::read_to_string(root.join(DIAGRAMS)).unwrap_or_default();
    if written == diagrams() {
        Ok(())
    } else {
        Err(format!(
            "{DIAGRAMS} is out of date: run cargo xtask diagrams"
        ))
    }
}

fn write_diagrams(root: &Path) -> Result<(), String> {
    std::fs::write(root.join(DIAGRAMS), diagrams()).map_err(|error| error.to_string())?;
    println!("wrote {DIAGRAMS}");
    Ok(())
}

fn diagrams() -> String {
    let mut text = String::from(
        "<!-- Generated by `cargo xtask diagrams` from each machine's TRANSITIONS. Don't edit by hand. -->\n\n\
         # State machines\n\n\
         Every stateful decision in Mirror is one of these machines: an enum whose pure \
         `step(state, event)` returns the next state and the effects for the shell to perform. \
         `crates/mirror-core/tests/transitions.rs` drives each `step` through every edge below and \
         fails if the code and the table disagree.\n",
    );
    diagram::<Live>(&mut text);
    diagram::<Navigator>(&mut text);
    diagram::<History>(&mut text);
    diagram::<Link>(&mut text);
    diagram::<Fade>(&mut text);
    diagram::<OutputSize>(&mut text);
    diagram::<Setup>(&mut text);
    diagram::<Display>(&mut text);
    text
}

fn diagram<M: StateMachine>(text: &mut String) {
    let id = |name: &str| name.replace(' ', "_");
    let mut states: Vec<&str> = M::TRANSITIONS
        .iter()
        .flat_map(|edge| [edge.from, edge.to])
        .collect();
    states.sort_unstable();
    states.dedup();
    let _ok = write!(
        text,
        "\n## {}\n\n{}\n\n```mermaid\nstateDiagram-v2\n",
        M::NAME,
        M::PURPOSE
    );
    for state in states.iter().filter(|state| state.contains(' ')) {
        let _ok = writeln!(text, "    state \"{state}\" as {}", id(state));
    }
    for edge in M::TRANSITIONS {
        let _ok = writeln!(
            text,
            "    {} --> {}: {}",
            id(edge.from),
            id(edge.to),
            edge.on
        );
    }
    text.push_str("```\n");
}
