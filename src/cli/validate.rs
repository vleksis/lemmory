use lemmory::Entry;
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
    let entries = vocabulary.entries();

    let entry_count = entries.len();
    let sense_count = entries.iter().flat_map(Entry::sense_views).count();

    write_stdout(&format!(
        "Validated successfully\nEntries: {entry_count}\nSenses: {sense_count}\n"
    ))
}
