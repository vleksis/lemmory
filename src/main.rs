use std::fs;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use lemmory::{Entry, render_entry, validate};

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
                    yaml_serde::from_slice(&bytes).unwrap()
                })
                .collect();

            if validate(&entries).is_ok() {
                println!("{:?}", entries);
            } else {
                println!("Something bad has happened")
            }
        }
        Command::Html { path } => {
            let bytes = fs::read(path).unwrap();
            let entry: Entry = yaml_serde::from_slice(&bytes).unwrap();
            let html = render_entry(&entry).unwrap();
            fs::write("card.html", html).unwrap();
        }
    };
}
