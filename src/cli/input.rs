use std::path::PathBuf;

use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;
use ignore::types::Types;
use ignore::types::TypesBuilder;
use lemmory::Vocabulary;
use lemmory::parse;
use lemmory::read_source;
use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use miette::bail;

use super::error::ErrorReport;

#[derive(Debug, clap::Args)]
#[group(skip)]
pub struct Args {
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,

    /// Process directories recursively
    #[arg(short, long)]
    pub recursive: bool,
}

pub fn load_vocabulary(input: &Args) -> Result<Vocabulary> {
    let files = collect_files(input)?;
    let sources = files
        .into_iter()
        .map(read_source)
        .collect::<Result<Vec<_>, _>>()?;
    let unvalidated = parse(sources).map_err(ErrorReport::from)?;
    Ok(unvalidated.validate().map_err(ErrorReport::from)?)
}

fn supported_types() -> Types {
    TypesBuilder::new()
        .add_defaults()
        .select("yaml")
        .build()
        .expect("built-in types must be valid")
}

fn collect_files(input: &Args) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in &input.paths {
        let metadata = std::fs::metadata(path)
            .into_diagnostic()
            .with_context(|| format!("Failed to inspect {}", path.display()))?;

        if metadata.is_file() {
            files.push(path.to_path_buf());
            continue;
        }

        if !metadata.is_dir() {
            bail!("{} is not a regular file or directory", path.display());
        }

        if !input.recursive {
            bail!(
                "{} is a directory; use -r or --recursive to include directories",
                path.display()
            );
        }

        let overrides = OverrideBuilder::new(path)
            .add("!.*")
            .into_diagnostic()?
            .build()
            .into_diagnostic()?;

        let walker = WalkBuilder::new(path)
            .types(supported_types())
            .overrides(overrides)
            .git_global(false)
            .git_exclude(false)
            .git_ignore(false)
            .build();

        for entry in walker {
            let entry = entry.into_diagnostic()?;

            if let Some(error) = entry.error() {
                bail!("{error}");
            }

            if entry.file_type().is_some_and(|ty| ty.is_file()) {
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
