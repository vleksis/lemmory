use clap::Parser;
use clap::Subcommand;
use miette::Result;

use super::export;
use super::serve;
use super::validate;

#[derive(Debug, Parser)]
#[command(name = "lemmory", version, about)]
struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate vocabulary files and report errors
    Validate(validate::Args),
    Export(export::Args),
    Serve(serve::Args),
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Validate(args) => validate::run(args),
        Command::Export(args) => export::run(args),
        Command::Serve(args) => serve::run(args),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }
}
