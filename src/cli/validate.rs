use miette::Result;

use super::input;
use super::load_vocabulary;

#[derive(Debug, clap::Args)]
#[group(skip)]
pub struct Args {
    #[command(flatten)]
    input: input::Args,
}

pub fn run(args: Args) -> Result<()> {
    load_vocabulary(&args.input).map(|_| ())
}
