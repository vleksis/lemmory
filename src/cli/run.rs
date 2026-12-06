use std::io;
use std::io::Write;

use clap::Parser;
use lemmory::ErrCollection;
use lemmory::export_tsv;
use lemmory::load_unvalidated;
use lemmory::read_source;
use lemmory::render_html;
use lemmory::web::app;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use tokio::runtime::Runtime;

use super::args::Cli;
use super::args::Command;
use super::paths::collect_files;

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

pub fn run() -> Result<()> {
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
