use std::fs;
use std::path::PathBuf;

use anyhow::bail;
use clap::Parser;
use clap::Subcommand;
use lemmory::Entry;
use lemmory::export_tsv;
use lemmory::get_entry;
use lemmory::render_entry;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "lemmory", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Read {
        paths: Vec<PathBuf>,
    },
    Html {
        path: PathBuf,
    },
    Export {
        paths: Vec<PathBuf>,

        /// Process directories with all its content
        #[arg(short, long)]
        recursive: bool,
    },
}

fn check_recursive(paths: &[PathBuf], recursive: bool) -> Result<(), anyhow::Error> {
    if !recursive && !paths.iter().all(|p| p.is_file()) {
        bail!("Wrong input");
    }

    Ok(())
}

fn collect_files(paths: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>, anyhow::Error> {
    check_recursive(paths, recursive)?;

    let mut files = Vec::new();
    for path in paths {
        for entry in WalkDir::new(path) {
            let entry = entry.unwrap();
            if entry.file_type().is_file() {
                files.push(entry.path().to_owned());
            }
        }
    }

    Ok(files)
}

fn load_entries(files: &[PathBuf]) -> Result<Vec<Entry>, anyhow::Error> {
    files
        .iter()
        .map(|f| -> Result<_, anyhow::Error> {
            let bytes = std::fs::read(f)?;
            let entry = get_entry(&bytes)?;
            Ok(entry)
        })
        .collect()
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
            let entry = get_entry(&bytes).unwrap();
            let html = render_entry(&entry).unwrap();
            fs::write("card.html", html).unwrap();
        }
        Command::Export { paths, recursive } => {
            let files = collect_files(&paths, recursive).unwrap();
            let entries = load_entries(&files).unwrap();

            std::print!(
                "{}",
                export_tsv(entries.iter().flat_map(Entry::sense_views))
            );
        }
    };
}
