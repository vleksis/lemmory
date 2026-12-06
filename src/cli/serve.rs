use lemmory::web::app;
use miette::IntoDiagnostic;
use miette::Result;
use tokio::runtime::Runtime;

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

    Ok(())
}
