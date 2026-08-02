//! cadence-forge — compose forge outputs into review packets.

mod render;
mod spec;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "cadence-forge",
    version,
    about = "Compose forge outputs into review packets (Markdown).",
    long_about = None,
)]
struct Cli {
    #[arg(short, action = clap::ArgAction::Count)]
    verbose: u8,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Render a packet spec to Markdown.
    Render {
        /// Path to the packet spec YAML.
        spec: PathBuf,
        /// Optional output path; defaults to stdout.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Inspect a packet spec without rendering.
    Spec {
        #[command(subcommand)]
        action: SpecAction,
    },
}

#[derive(Subcommand, Debug)]
enum SpecAction {
    /// List sections in a packet spec.
    Sections {
        spec: PathBuf,
    },
    /// Print the spec back as canonical YAML.
    Print {
        spec: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    match cli.command {
        Command::Render { spec, output } => {
            let s = spec::load(&spec)?;
            let md = render::render(&s, &spec)?;
            match output {
                Some(p) => std::fs::write(&p, md)?,
                None => println!("{md}"),
            }
        }
        Command::Spec { action } => match action {
            SpecAction::Sections { spec } => {
                let s = spec::load(&spec)?;
                for (i, sec) in s.sections.iter().enumerate() {
                    let desc = sec.description.as_deref().unwrap_or("(no description)");
                    println!(
                        "{:>2}. {:24}  {}",
                        i + 1,
                        truncate(&sec.heading, 24),
                        desc
                    );
                }
            }
            SpecAction::Print { spec } => {
                let s = spec::load(&spec)?;
                println!("{}", serde_yaml::to_string(&s)?);
            }
        },
    }
    Ok(())
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max.saturating_sub(1)])
    }
}

fn init_tracing(verbosity: u8) {
    let level = match verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| format!("cadence_forge={level}"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}
