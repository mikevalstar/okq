//! okq — the query and navigation layer for Open Knowledge Format (OKF)
//! bundles. See docs/ (the design overview + ADRs) for the design.
//!
//! This crate is structured library-first: all logic lives here and the thin
//! `okq` binary just calls [`run`], so commands are testable without a process.

pub mod cli;
pub mod commands;
pub mod error;
pub mod graph;
pub mod ignore;
pub mod index;
pub mod model;
pub mod sections;
pub mod tags;
pub mod templates;
pub mod trust;
pub mod view;
pub mod wikilinks;
pub mod yaml_json;

use clap::Parser;

use cli::{Cli, Command};
use error::{AppError, exit};

/// Parses argv, runs the requested command, and returns the process exit code.
/// On success a command yields its own exit code (`0`, or `3` for a `--check`
/// that found issues — ADR-0004); errors map through [`AppError::exit_code`].
pub fn run() -> i32 {
    let cli = Cli::parse();
    if !matches!(
        cli.command,
        Command::Migrate(_)
            | Command::Schema(_)
            | Command::Spec(_)
            | Command::Skills(_)
            | Command::Init(_)
    ) && !matches!(&cli.command, Command::New(args) if args.list)
    {
        commands::migrate::warn_version(&cli.bundle);
    }
    match dispatch(&cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("okq: error: {e}");
            e.exit_code()
        }
    }
}

/// Runs the chosen command and returns its success exit code.
fn dispatch(cli: &Cli) -> Result<i32, AppError> {
    match &cli.command {
        Command::Get(args) => {
            let got = commands::get::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::get::to_json(&got));
            } else {
                let mut out = anstream::stdout().lock();
                commands::get::render_human(&mut out, &got, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Find(args) => {
            let found = commands::find::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::find::to_json(&found));
            } else if found.results.is_empty() {
                eprintln!("No concepts match.");
            } else {
                let mut out = anstream::stdout().lock();
                commands::find::render_human(&mut out, &found, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Search(args) => {
            let found = commands::search::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::search::to_json(&found));
            } else if found.results.is_empty() {
                eprintln!("No matches for {:?}.", found.query);
            } else {
                let mut out = anstream::stdout().lock();
                commands::search::render_human(&mut out, &found, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Neighbors(args) => {
            let out = commands::graph::neighbors(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::graph::to_json(&out));
            } else if out.results.is_empty() {
                eprintln!("No neighbors of {:?}.", out.concept);
            } else {
                let mut w = anstream::stdout().lock();
                commands::graph::render_nodes(&mut w, &out, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Backlinks(args) => {
            let out = commands::graph::backlinks(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::graph::to_json(&out));
            } else if out.results.is_empty() {
                eprintln!("No backlinks to {:?}.", out.concept);
            } else {
                let mut w = anstream::stdout().lock();
                commands::graph::render_nodes(&mut w, &out, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Path(args) => {
            let out = commands::graph::path(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::graph::to_json(&out));
            } else if !out.found {
                eprintln!("No path from {:?} to {:?}.", out.from, out.to);
            } else {
                let mut w = anstream::stdout().lock();
                commands::graph::render_path(&mut w, &out, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Orphans(args) => {
            let out = commands::graph::orphans(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::graph::to_json(&out));
            } else if out.results.is_empty() {
                eprintln!("No orphans.");
            } else {
                let mut w = anstream::stdout().lock();
                commands::graph::render_orphans(&mut w, &out, cli.no_color)?;
            }
            Ok(check_code(args.check, out.count))
        }
        Command::Deadlinks(args) => {
            let out = commands::graph::deadlinks(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::graph::to_json(&out));
            } else if out.results.is_empty() {
                eprintln!("No dead links.");
            } else {
                let mut w = anstream::stdout().lock();
                commands::graph::render_deadlinks(&mut w, &out, cli.no_color)?;
            }
            Ok(check_code(args.check, out.count))
        }
        Command::Stats(args) => {
            let out = commands::stats::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::stats::to_json(&out));
            } else {
                let mut w = anstream::stdout().lock();
                commands::stats::render_human(&mut w, &out, args.top, cli.no_color)?;
            }
            Ok(exit::SUCCESS)
        }
        Command::Index(args) => {
            let out = commands::index::run(&cli.bundle, args, cli.no_ignore)?;
            let stale = out.files.iter().filter(|f| f.verb != "unchanged").count();
            if cli.json {
                println!("{}", commands::index::to_json(&out));
            } else {
                for f in &out.files {
                    eprintln!("  {:>9}  {} ({} concept(s))", f.verb, f.path, f.concepts);
                }
                if args.check && stale > 0 {
                    eprintln!("{stale} index.md listing(s) out of date.");
                } else {
                    eprintln!("{} index.md listing(s) up to date.", out.files.len());
                }
            }
            Ok(check_code(args.check, stale))
        }
        Command::Validate(args) => {
            let out = commands::validate::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::validate::to_json(&out));
            } else {
                if !out.diagnostics.is_empty() {
                    let mut w = anstream::stdout().lock();
                    commands::validate::render_human(&mut w, &out, cli.no_color)?;
                }
                eprintln!(
                    "{}: {} error(s), {} warning(s), {} info(s).",
                    if out.conformant {
                        "conformant"
                    } else {
                        "not conformant"
                    },
                    out.errors,
                    out.warnings,
                    out.infos
                );
            }
            Ok(check_code(args.check, out.errors))
        }
        Command::Lint(args) => {
            let out = commands::lint::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!("{}", commands::lint::to_json(&out));
            } else {
                if !out.diagnostics.is_empty() {
                    let mut w = anstream::stdout().lock();
                    commands::lint::render_human(&mut w, &out, cli.no_color)?;
                }
                eprintln!(
                    "{} finding(s): {} warning(s), {} info(s).",
                    out.findings, out.warnings, out.infos
                );
            }
            Ok(check_code(args.check, out.findings))
        }
        Command::Migrate(args) => {
            let report = commands::migrate::run(&cli.bundle, args, cli.no_ignore)?;
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).expect("serializable report")
                );
            } else {
                report.render(&mut std::io::stdout().lock())?;
            }
            Ok(check_code(args.check, usize::from(!report.complete)))
        }
        Command::Schema(args) => {
            let value = commands::schema::run(args)?;
            println!("{}", commands::schema::to_json(&value));
            Ok(exit::SUCCESS)
        }
        Command::Spec(args) => {
            let out = commands::spec::run(args)?;
            if cli.json {
                println!("{}", commands::spec::to_json(&out));
            } else {
                // Verbatim: the promise is the exact spec text, so no added
                // header/footer and no println-appended newline.
                print!("{}", out.text);
            }
            Ok(exit::SUCCESS)
        }
        Command::Init(_) => {
            let report = commands::scaffold::init(&cli.bundle, cli.no_ignore)?;
            for action in &report {
                eprintln!("  {:>7}  {}", action.verb, action.path);
            }
            eprintln!(
                "Initialized OKF bundle. Try: okq --bundle {} stats",
                cli.bundle.display()
            );
            Ok(exit::SUCCESS)
        }
        Command::New(args) => {
            if args.list {
                println!("{}", commands::scaffold::TYPES.join("\n"));
                return Ok(exit::SUCCESS);
            }
            let type_ = args.type_.as_deref().ok_or_else(|| {
                AppError::Usage("a type is required: okq new <adr|feature> \"<title>\"".into())
            })?;
            let title = args.title.as_deref().ok_or_else(|| {
                AppError::Usage(format!("a title is required: okq new {type_} \"<title>\""))
            })?;
            let path = commands::scaffold::new(&cli.bundle, type_, title)?;
            // stdout stays the path alone (pipeable); the nudge goes to stderr.
            // `new` deliberately doesn't rewrite index.md itself — writing files
            // the caller didn't name is a surprise in a scripted context.
            println!("{}", path.display());
            eprintln!("Run `okq index` to add it to the directory listing.");
            Ok(exit::SUCCESS)
        }
        Command::Skills(args) => match &args.action {
            cli::SkillsAction::List => {
                let skills = commands::skills::list();
                if cli.json {
                    let value = serde_json::json!({
                        "schema": "okq.skills-list/v1",
                        "count": skills.len(),
                        "skills": skills.iter()
                            .map(|s| serde_json::json!({"name": s.name, "description": s.description}))
                            .collect::<Vec<_>>(),
                    });
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&value).unwrap_or_default()
                    );
                } else {
                    for s in &skills {
                        println!("{}\n    {}", s.name, s.description);
                    }
                }
                Ok(exit::SUCCESS)
            }
            cli::SkillsAction::Install(args) => {
                if args.via_skills_sh {
                    commands::skills::run_skills_sh()?;
                    return Ok(exit::SUCCESS);
                }
                let report = commands::skills::install(args.global, args.from_repo)?;
                if cli.json {
                    println!("{}", commands::skills::to_json(&report));
                } else {
                    for s in &report.skills {
                        let how = if s.linked {
                            "linked"
                        } else if s.note.is_empty() {
                            "copied"
                        } else {
                            "skipped link"
                        };
                        eprintln!("  {:>7}  {} ({how})", s.verb, s.name);
                        if !s.note.is_empty() {
                            eprintln!("           note: {}", s.note);
                        }
                    }
                    eprintln!(
                        "Installed {} {} skill(s) to {} (linked into {}). Invoke with /okq-explore.",
                        report.skills.len(),
                        report.source,
                        report.base_dir.display(),
                        report.link_dir.display(),
                    );
                }
                Ok(exit::SUCCESS)
            }
        },
    }
}

/// Maps a health-check outcome to an exit code: `3` when `--check` and issues
/// were found, else `0` (ADR-0004).
fn check_code(check: bool, count: usize) -> i32 {
    if check && count > 0 {
        exit::CHECK_FAILED
    } else {
        exit::SUCCESS
    }
}
