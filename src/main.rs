use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use clap::Args;
use clap::Parser;
use clap::Subcommand;
use lemmory::ErrCollection;
use lemmory::export_tsv;
use lemmory::load_unvalidated;
use lemmory::read_source;
use lemmory::render_html;
use lemmory::web::app;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use miette::bail;
use tokio::runtime::Runtime;
use walkdir::WalkDir;

#[derive(Debug, Parser)]
#[command(name = "lemmory", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate vocabulary files and report errors
    Validate(InputArgs),
    Html(InputArgs),
    Export(InputArgs),
    Serve(InputArgs),
}

#[derive(Debug, Args)]
struct InputArgs {
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Process directories recursively
    #[arg(short, long)]
    recursive: bool,
}

impl Command {
    fn input(&self) -> &InputArgs {
        match self {
            Self::Validate(input)
            | Self::Html(input)
            | Self::Export(input)
            | Self::Serve(input) => input,
        }
    }
}

fn is_yaml(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("yaml" | "yml")
    )
}

fn collect_files(paths: &[impl AsRef<Path>], recursive: bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        let path = path.as_ref();
        let metadata = fs::metadata(path)
            .into_diagnostic()
            .with_context(|| format!("Failed to inspect {}", path.display()))?;

        if metadata.is_file() {
            files.push(path.to_path_buf());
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
            if entry.file_type().is_file() && is_yaml(entry.path()) {
                files.push(entry.into_path());
            }
        }
    }

    files.sort();
    files.dedup();

    if files.is_empty() {
        bail!("No YAML files found");
    }

    Ok(files)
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
    let input = cli.command.input();
    let files = collect_files(&input.paths, input.recursive)?;
    let sources = files
        .iter()
        .map(read_source)
        .collect::<Result<Vec<_>, _>>()?;
    let unvalidated = load_unvalidated(sources).map_err(ErrCollection::from)?;
    let vocabulary = unvalidated.validate().map_err(ErrCollection::from)?;

    let output = match cli.command {
        Command::Validate(_) => return Ok(()),
        Command::Html(_) => render_html(&vocabulary)
            .into_diagnostic()
            .context("Failed to render vocabulary as HTML")?,
        Command::Export(_) => export_tsv(&vocabulary)
            .into_diagnostic()
            .context("Failed to export vocabulary as TSV")?,
        Command::Serve(_) => {
            let rt = Runtime::new().into_diagnostic()?;
            rt.block_on(async {
                let app = app(vocabulary);
                let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
                    .await
                    .into_diagnostic()?;

                write_stdout("http://127.0.0.1:3000/")?;

                axum::serve(listener, app).await.into_diagnostic()?;
                Ok::<(), miette::Error>(())
            })
            .unwrap();
            "amogus".to_owned()
        }
    };

    write_stdout(&output)
}
