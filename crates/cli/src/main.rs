//! `karasu` — command-line checks for KarasuFlow data files.
//!
//! Useful for pet artists, profile authors and CI. It only reads files; it
//! never moves windows or launches apps.

use std::path::Path;
use std::process::ExitCode;

use karasuflow_core::pet;
use karasuflow_core::policy::{self, Grants, Routine};
use karasuflow_core::ui_state::UiSnapshot;
use karasuflow_core::workspace::Profile;

const USAGE: &str = "\
karasu — check KarasuFlow data files

USAGE:
    karasu pet <pack-folder>                     Validate a pet pack (manifest + frames)
    karasu profile <profile.json>                Validate a workspace profile
    karasu routine <routine.json> [grants.json]  Validate a routine and preview it (dry run)
    karasu ui-state <snapshot.json>              Validate a structured UI snapshot
    karasu help                                  Show this message
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// Runs a command and returns what to print. Kept separate from `main` for tests.
fn run(args: &[String]) -> Result<String, String> {
    let arg = |i: usize| args.get(i).map(String::as_str);
    match (arg(0), arg(1), arg(2), args.len()) {
        (None | Some("help" | "-h" | "--help"), _, _, _) => Ok(USAGE.trim_end().to_owned()),
        (Some("pet"), Some(dir), None, 2) => check_pet(Path::new(dir)),
        (Some("profile"), Some(file), None, 2) => check_profile(Path::new(file)),
        (Some("routine"), Some(file), grants, 2 | 3) => {
            check_routine(Path::new(file), grants.map(Path::new))
        }
        (Some("ui-state"), Some(file), None, 2) => check_ui_state(Path::new(file)),
        _ => Err(format!("unrecognized arguments\n\n{}", USAGE.trim_end())),
    }
}

fn read(path: &Path) -> Result<String, String> {
    karasuflow_core::read_text_limited(path, karasuflow_core::MAX_JSON_BYTES)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
}

fn check_pet(dir: &Path) -> Result<String, String> {
    match pet::validate_pack_dir(dir) {
        Ok(m) => Ok(format!(
            "OK: pet pack {:?} ({}) with {} state(s), license {}",
            m.name,
            m.id,
            m.states.len(),
            m.license
        )),
        Err(issues) => {
            let mut msg = format!("pet pack has {} problem(s):", issues.len());
            for issue in issues {
                msg.push_str(&format!("\n  - {issue}"));
            }
            Err(msg)
        }
    }
}

fn check_profile(file: &Path) -> Result<String, String> {
    let p = Profile::from_json(&read(file)?).map_err(|e| e.to_string())?;
    Ok(format!(
        "OK: profile {:?} with {} window(s)",
        p.name,
        p.windows.len()
    ))
}

fn check_routine(file: &Path, grants: Option<&Path>) -> Result<String, String> {
    let routine = Routine::from_json(&read(file)?).map_err(|e| e.to_string())?;
    let grants: Grants = match grants {
        Some(g) => serde_json::from_str(&read(g)?).map_err(|e| format!("grants: {e}"))?,
        None => Grants::default(),
    };
    // Profiles and windows are unknown to a static check, so assume referenced ones exist.
    let mut ctx = policy::Context::default();
    for step in &routine.steps {
        match step {
            policy::Action::ApplyProfile { profile } => {
                ctx.profiles.insert(profile.clone());
            }
            policy::Action::MoveWindow { window, .. } => {
                ctx.live_windows.insert(window.clone());
            }
            policy::Action::OpenApp { .. } => {}
        }
    }
    let mut out = format!(
        "routine {:?}: {} step(s) (dry run)",
        routine.name,
        routine.steps.len()
    );
    for (i, (step, decision)) in routine
        .steps
        .iter()
        .zip(routine.preview(&grants, &ctx))
        .enumerate()
    {
        let verdict = match decision {
            Ok(()) => "allowed".to_owned(),
            Err(d) => format!("DENIED: {d}"),
        };
        out.push_str(&format!("\n  {}. {:?} -> {verdict}", i + 1, step));
    }
    Ok(out)
}

fn check_ui_state(file: &Path) -> Result<String, String> {
    let s = UiSnapshot::from_json(&read(file)?).map_err(|e| e.to_string())?;
    Ok(format!(
        "OK: snapshot {:?} with {} element(s){}",
        s.snapshot_id,
        s.elements.len(),
        if s.truncated { " (truncated)" } else { "" }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(path: &str) -> String {
        format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"))
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn help_and_bad_args() {
        assert!(run(&[]).expect("help").contains("USAGE"));
        assert!(run(&args(&["fly"])).is_err());
        assert!(run(&args(&["profile"])).is_err());
    }

    #[test]
    fn checks_every_example_file() {
        let pet = run(&args(&["pet", &repo("examples/pets/karasu-crow")])).expect("pet");
        assert!(pet.starts_with("OK"));
        let profile = run(&args(&["profile", &repo("examples/profiles/study.json")])).expect("p");
        assert!(profile.contains("2 window(s)"));
        let ui = run(&args(&[
            "ui-state",
            &repo("examples/ui-state.example.json"),
        ]))
        .expect("ui");
        assert!(ui.starts_with("OK"));
    }

    #[test]
    fn routine_preview_denies_without_grants_and_allows_with_them() {
        let routine = repo("examples/routines/morning.json");
        let denied = run(&args(&["routine", &routine])).expect("routine");
        assert!(denied.contains("DENIED"));
        let grants = repo("examples/routines/grants.json");
        let allowed = run(&args(&["routine", &routine, &grants])).expect("routine");
        assert!(!allowed.contains("DENIED"), "{allowed}");
    }

    #[test]
    fn oversized_files_are_refused_before_parsing() {
        let path = std::env::temp_dir().join(format!("karasu-huge-{}.json", std::process::id()));
        std::fs::write(&path, vec![b' '; 2 * 1024 * 1024]).expect("write");
        let err =
            run(&args(&["profile", path.to_str().expect("utf-8 path")])).expect_err("too big");
        let _ = std::fs::remove_file(&path);
        assert!(err.contains("larger than"), "{err}");
    }

    #[test]
    fn missing_files_are_reported() {
        let err = run(&args(&["profile", "does-not-exist.json"])).expect_err("missing");
        assert!(err.contains("cannot read"));
    }
}
