use anyhow::Result;
use arf_cli::{Store, ROADMAP_TEMPLATE, SPEC_TEMPLATE};
use clap::{Parser, Subcommand, ValueEnum};
use std::{fs, path::PathBuf};
#[derive(Parser)]
#[command(
    version,
    about = "Write and validate specifications and roadmaps in .arf/"
)]
struct Cli {
    #[arg(long, global = true, default_value = ".")]
    project: PathBuf,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Create an ordinary .arf/specs directory; does not require Git
    Init,
    /// Print an editable draft template to stdout
    Template {
        #[arg(value_enum)]
        kind: Kind,
    },
    Spec {
        #[command(subcommand)]
        command: SpecCommand,
    },
    Roadmap {
        #[command(subcommand)]
        command: RoadmapCommand,
    },
    /// Validate all specs, roadmap references and dependency ordering
    Check {
        /// Also require every document to be ready
        #[arg(long)]
        ready: bool,
    },
}
#[derive(Clone, ValueEnum)]
enum Kind {
    Spec,
    Roadmap,
}
#[derive(Subcommand)]
enum SpecCommand {
    /// Write a new spec from TOML; never overwrite an existing document
    New {
        name: String,
        #[arg(long)]
        from: PathBuf,
    },
    List,
    Show {
        name: String,
    },
}
#[derive(Subcommand)]
enum RoadmapCommand {
    /// Write a new roadmap from TOML after validating its referenced specs
    New {
        #[arg(long)]
        from: PathBuf,
    },
    Show,
}
fn emit(value: impl serde::Serialize, json: bool, human: impl FnOnce()) -> Result<()> {
    if json {
        println!(
            "{}",
            serde_json::to_string(&serde_json::json!({"schema_version": 2, "data": value}))?
        );
    } else {
        human();
    }
    Ok(())
}
fn run(cli: &Cli) -> Result<()> {
    let store = Store::new(&cli.project);
    match &cli.command {
        Command::Init => {
            store.init()?;
            emit("initialized", cli.json, || {
                println!("Initialized .arf/specs/")
            })?;
        }
        Command::Template { kind } => {
            let text = match kind {
                Kind::Spec => SPEC_TEMPLATE,
                Kind::Roadmap => ROADMAP_TEMPLATE,
            };
            emit(text, cli.json, || print!("{text}"))?;
        }
        Command::Spec { command } => match command {
            SpecCommand::New { name, from } => {
                store.write_spec(name, &fs::read_to_string(from)?)?;
                emit(name, cli.json, || println!("Created spec {name}"))?;
            }
            SpecCommand::List => {
                let names = store.list()?;
                emit(&names, cli.json, || {
                    for name in &names {
                        println!("{name}");
                    }
                })?;
            }
            SpecCommand::Show { name } => {
                let spec = store.spec(name)?;
                let text = toml::to_string_pretty(&spec)?;
                emit(&spec, cli.json, || print!("{text}"))?;
            }
        },
        Command::Roadmap { command } => match command {
            RoadmapCommand::New { from } => {
                store.write_roadmap(&fs::read_to_string(from)?)?;
                emit("created", cli.json, || println!("Created .arf/roadmap.arf"))?;
            }
            RoadmapCommand::Show => {
                let roadmap = store.roadmap()?;
                let text = toml::to_string_pretty(&roadmap)?;
                emit(&roadmap, cli.json, || print!("{text}"))?;
            }
        },
        Command::Check { ready } => {
            let count = store.check(*ready)?;
            emit(
                serde_json::json!({"specs": count, "ready_required": ready, "scope": "structure"}),
                cli.json,
                || {
                    println!(
                        "Valid structure: {count} specs and roadmap (not a correctness review)"
                    )
                },
            )?;
        }
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            if cli.json {
                eprintln!(
                    "{}",
                    serde_json::json!({"schema_version": 2, "error": format!("{error:#}")})
                );
            } else {
                eprintln!("arf: {error:#}");
            }
            std::process::ExitCode::FAILURE
        }
    }
}
