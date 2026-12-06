use lemmory::export_tsv;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;

use super::input;
use super::load_vocabulary;
use super::write_stdout;

#[derive(Debug, clap::Args)]
#[group(skip)]
pub struct Args {
    #[command(flatten)]
    input: input::Args,
}

pub fn run(args: Args) -> Result<()> {
    let vocabulary = load_vocabulary(&args.input)?;
    let output = export_tsv(&vocabulary)
        .into_diagnostic()
        .context("Failed to export vocabulary as TSV")?;
    write_stdout(&output)
}
