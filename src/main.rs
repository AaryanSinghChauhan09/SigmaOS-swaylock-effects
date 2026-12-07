//! swaylock-effects — SigmaOS lock-screen effect preset manager.
//!
//! Usage:
//!   swaylock-effects list [file]          List presets (builtins+user)
//!   swaylock-effects show <name> [file]   Show preset as JSON + args
//!   swaylock-effects cmdline <name> [file]
//!                                       Print the swaylock command line
//!   swaylock-effects run <name> [file]    Exec swaylock-effects with the
//!                                         preset's args (needs a seat)
//!   swaylock-effects add <name> <json> [file]
//!                                       Add/replace a user preset
//!   swaylock-effects remove <name> [file] Remove a user preset
//!
//! User presets: $XDG_CONFIG_HOME/swaylock-effects/presets.json

use sigmaos_swaylock_effects::effects::{EffectSet, PresetRegistry};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

fn user_path() -> PathBuf {
    PresetRegistry::default_user_path()
}

fn load(
    args: &[String],
    idx: usize,
) -> Result<PresetRegistry, sigmaos_swaylock_effects::effects::EffectError> {
    // merge builtins with user presets from file (arg idx or default)
    let mut reg = PresetRegistry::with_builtins();
    let path = args.get(idx).map(PathBuf::from).unwrap_or_else(user_path);
    let user = PresetRegistry::load_user(&path)?;
    for p in user.all() {
        // overlay user presets (all() returns &Preset; clone effects)
        reg.upsert(p.clone());
    }
    Ok(reg)
}

fn emit(s: &str) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match out.write_all(s.as_bytes()).and_then(|_| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("swaylock-effects: write failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: swaylock-effects list|show|cmdline|run|add|remove [args]");
    std::process::exit(2);
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("swaylock-effects: {e}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };

    match cmd.as_str() {
        "list" => match load(&args, 1) {
            Ok(reg) => {
                let mut s = String::new();
                for p in reg.all() {
                    s.push_str(&format!("{}\t{}\n", p.name, p.description));
                }
                emit(&s)
            }
            Err(e) => fail(e),
        },
        "show" => {
            let Some(name) = args.get(1) else { usage() };
            match load(&args, 2).and_then(|r| {
                r.get(name).cloned().ok_or_else(|| {
                    sigmaos_swaylock_effects::effects::EffectError::NotFound(name.clone())
                })
            }) {
                Ok(p) => match serde_json::to_string_pretty(&p.effects) {
                    Ok(j) => emit(&format!(
                        "{j}\n\nargs: {}\n",
                        p.effects.to_command_line("swaylock-effects")
                    )),
                    Err(e) => fail(e),
                },
                Err(e) => fail(e),
            }
        }
        "cmdline" => {
            let Some(name) = args.get(1) else { usage() };
            match load(&args, 2) {
                Ok(reg) => match reg.get(name) {
                    Some(p) => emit(&format!(
                        "{}\n",
                        p.effects.to_command_line("swaylock-effects")
                    )),
                    None => fail(format!("no preset '{name}'")),
                },
                Err(e) => fail(e),
            }
        }
        "run" => {
            let Some(name) = args.get(1) else { usage() };
            match load(&args, 2) {
                Ok(reg) => match reg.get(name) {
                    Some(p) => {
                        let args = p.effects.to_args();
                        let status = Command::new("swaylock-effects").args(&args).status();
                        match status {
                            Ok(s) if s.success() => ExitCode::SUCCESS,
                            Ok(s) => {
                                eprintln!("swaylock-effects: exited {s}");
                                ExitCode::FAILURE
                            }
                            Err(e) => fail(format!("exec swaylock-effects: {e}")),
                        }
                    }
                    None => fail(format!("no preset '{name}'")),
                },
                Err(e) => fail(e),
            }
        }
        "add" => {
            let (Some(name), Some(json)) = (args.get(1), args.get(2)) else {
                usage()
            };
            let fx: EffectSet = match serde_json::from_str(json) {
                Ok(f) => f,
                Err(e) => return fail(format!("bad preset json: {e}")),
            };
            let path = args.get(3).map(PathBuf::from).unwrap_or_else(user_path);
            let mut user = match PresetRegistry::load_user(&path) {
                Ok(u) => u,
                Err(e) => return fail(e),
            };
            match user.add(name, fx).and_then(|_| user.save_user(&path)) {
                Ok(()) => {
                    println!("added preset {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "remove" => {
            let Some(name) = args.get(1) else { usage() };
            let path = args.get(2).map(PathBuf::from).unwrap_or_else(user_path);
            let mut user = match PresetRegistry::load_user(&path) {
                Ok(u) => u,
                Err(e) => return fail(e),
            };
            if !user.remove(name) {
                return fail(format!("no user preset '{name}'"));
            }
            match user.save_user(&path) {
                Ok(()) => {
                    println!("removed preset {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}
