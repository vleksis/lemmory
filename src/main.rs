use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use clap::Parser;
use clap::Subcommand;
use lemmory::Entry;
use lemmory::export_tsv;
use lemmory::get_entry;
use lemmory::render_entry;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use miette::bail;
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

fn collect_files(paths: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        let metadata = fs::metadata(path)
            .into_diagnostic()
            .with_context(|| format!("Failed to inspect {}", path.display()))?;

        if metadata.is_file() {
            files.push(path.clone());
            continue;
        }

        if !metadata.is_dir() {
            bail!("{} is not a regular file or directory", path.display());
        }

        if !recursive {
            bail!(
                "{} is a directory; use -r or --recursive to include directories",
                path.display()
            );
        }

        for entry in WalkDir::new(path) {
            let entry = entry
                .into_diagnostic()
                .with_context(|| format!("Failed to traverse directory {}", path.display()))?;
            if entry.file_type().is_file() {
                files.push(entry.into_path());
            }
        }
    }

    Ok(files)
}

fn load_entry(path: &Path) -> Result<Entry> {
    let bytes = fs::read(path)
        .into_diagnostic()
        .with_context(|| format!("Failed to read {}", path.display()))?;
    get_entry(&bytes)
        .into_diagnostic()
        .with_context(|| format!("Invalid vocabulary entry in {}", path.display()))
}

fn load_entries(paths: &[PathBuf]) -> Result<Vec<Entry>> {
    paths.iter().map(|path| load_entry(path)).collect()
}

fn write_stdout(output: &str) -> Result<()> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(output.as_bytes())
        .into_diagnostic()
        .context("Failed to write to stdout")?;
    stdout
        .flush()
        .into_diagnostic()
        .context("Failed to flush stdout")
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Read { paths } => {
            let entries = load_entries(&paths)?;
            write_stdout(&format!("{entries:?}\n"))?;
        }
        Command::Html { path } => {
            let entry = load_entry(&path)?;
            let html = render_entry(&entry)
                .into_diagnostic()
                .with_context(|| format!("Failed to render {} as HTML", path.display()))?;
            write_stdout(&html)?;
        }
        Command::Export { paths, recursive } => {
            let files = collect_files(&paths, recursive)?;
            let entries = load_entries(&files)?;
            let tsv = export_tsv(entries.iter().flat_map(Entry::sense_views));
            write_stdout(&tsv)?;
        }
    }

    Ok(())
}
