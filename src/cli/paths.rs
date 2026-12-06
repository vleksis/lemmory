use std::path::Path;
use std::path::PathBuf;

use miette::Context;
use miette::IntoDiagnostic;
use miette::Result;
use miette::bail;
use walkdir::WalkDir;

fn is_yaml(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("yaml" | "yml")
    )
}

pub fn collect_files(paths: &[impl AsRef<Path>], recursive: bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        let path = path.as_ref();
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
