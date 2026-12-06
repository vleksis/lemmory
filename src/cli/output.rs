use std::io;
use std::io::Write;

use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;

pub fn write_stdout(output: &str) -> Result<()> {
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
