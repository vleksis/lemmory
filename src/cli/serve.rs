use std::net::Ipv4Addr;

use lemmory::web::App;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use super::input;
use super::load_vocabulary;

#[derive(Debug, clap::Args)]
#[group(skip)]
pub struct Args {
    #[command(flatten)]
    input: input::Args,

    #[arg(short, long, default_value_t = 3000)]
    port: u16,
}

pub fn run(args: Args) -> Result<()> {
    let vocabulary = load_vocabulary(&args.input)?;
    let app = App::new(vocabulary)
        .into_diagnostic()
        .context("Failed to initialize the web app")?;

    let rt = Runtime::new().into_diagnostic()?;
    rt.block_on(async {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, args.port))
            .await
            .into_diagnostic()
            .context("Failed to bind TCP listener")?;

        let addr = listener.local_addr().into_diagnostic()?;
        println!("Listening on http://{addr}");

        axum::serve(listener, app.into_router())
            .await
            .into_diagnostic()
            .context("Failed to serve application")
    })
}
