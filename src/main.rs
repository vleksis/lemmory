use std::fs;
use std::path::PathBuf;

use clap::Parser;
use clap::Subcommand;
use lemmory::Entry;
use lemmory::get_entry;
use lemmory::render_entry;

#[derive(Parser)]
#[command(name = "lemmory", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Read { paths: Vec<PathBuf> },
    Html { path: PathBuf },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Read { paths } => {
            let entries: Vec<Entry> = paths
                .iter()
                .map(|path| {
                    let bytes = fs::read(path).unwrap();
                    get_entry(&bytes).unwrap()
                })
                .collect();

            println!("{:?}", entries);
        }
        Command::Html { path } => {
            let bytes = fs::read(path).unwrap();
            let entry: Entry = yaml_serde::from_slice(&bytes).unwrap();
            let html = render_entry(&entry).unwrap();
            fs::write("card.html", html).unwrap();
        }
    };
}
