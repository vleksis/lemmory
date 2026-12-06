use std::path::PathBuf;

use clap::Args;
use clap::Parser;
use clap::Subcommand;

#[derive(Debug, Parser)]
#[command(name = "lemmory", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Validate vocabulary files and report errors
    Validate(InputArgs),
    Html(InputArgs),
    Export(InputArgs),
    Serve(InputArgs),
}

#[derive(Debug, Args)]
pub struct InputArgs {
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,

    /// Process directories recursively
    #[arg(short, long)]
    pub recursive: bool,
}

impl Command {
    pub fn input(&self) -> &InputArgs {
        match self {
            Self::Validate(input)
            | Self::Html(input)
            | Self::Export(input)
            | Self::Serve(input) => input,
        }
    }
}
