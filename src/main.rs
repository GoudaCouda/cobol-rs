#![forbid(unsafe_code)]

use cobol_rs::{parse_file_with_options, SourceFormat};
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
};

fn main() -> ExitCode {
    match run() {
        Ok(Some(ir)) => {
            println!("{ir}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<Option<Value>, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() {
        return Err(
            "usage: cobol-rs SOURCE [--format FIXED|VARIABLE|TANDEM] [-I DIR] [--copybook-ext EXT,...] [--ignore-syntax-errors] | --manifest FILE --output-dir DIR ..."
                .to_owned(),
        );
    }

    let mut manifest_path: Option<PathBuf> = None;
    let mut output_dir: Option<PathBuf> = None;
    let mut source_path: Option<PathBuf> = None;
    let mut format = SourceFormat::Fixed;
    let mut ignore_syntax_errors = false;
    let mut jobs: Option<usize> = None;
    let mut directories = Vec::new();
    let mut extensions: Vec<String> = vec!["cpy", "cbl", "cob", "copy", "inc", "txt", ""]
        .into_iter()
        .map(str::to_owned)
        .collect();

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].to_str() {
            Some("--manifest") => {
                idx += 1;
                let value = args.get(idx).ok_or("expected path after --manifest")?;
                manifest_path = Some(PathBuf::from(value));
            }
            Some("--output-dir") => {
                idx += 1;
                let value = args.get(idx).ok_or("expected directory after --output-dir")?;
                output_dir = Some(PathBuf::from(value));
            }
            Some("--format") => {
                idx += 1;
                let value = args.get(idx).ok_or("expected format after --format")?;
                let value = value.to_str().ok_or("invalid format encoding")?;
                format = SourceFormat::from_arg(value)?;
            }
            Some("--ignore-syntax-errors") => ignore_syntax_errors = true,
            Some("-j" | "--jobs") => {
                idx += 1;
                let value = args
                    .get(idx)
                    .and_then(|v| v.to_str())
                    .ok_or("expected positive integer after --jobs")?;
                let parsed: usize = value
                    .parse()
                    .map_err(|_| format!("invalid --jobs value: {value}"))?;
                if parsed == 0 {
                    return Err("--jobs must be at least 1".to_owned());
                }
                jobs = Some(parsed);
            }
            Some("-I") => {
                idx += 1;
                let value = args.get(idx).ok_or("expected a directory after -I")?;
                directories.push(PathBuf::from(value));
            }
            Some("--copybook-ext") => {
                idx += 1;
                let value = args.get(idx).ok_or("expected a list after --copybook-ext")?;
                extensions = value
                    .to_str()
                    .ok_or("invalid extension encoding")?
                    .split(',')
                    .map(|ext| ext.trim().trim_start_matches('.').to_owned())
                    .collect();
            }
            Some(pos) if !pos.starts_with('-') => {
                if source_path.is_none() && manifest_path.is_none() {
                    source_path = Some(PathBuf::from(pos));
                } else if manifest_path.is_some()
                    && matches!(
                        pos.to_ascii_uppercase().as_str(),
                        "FIXED" | "VARIABLE" | "TANDEM"
                    )
                {
                    format = SourceFormat::from_arg(pos)?;
                } else {
                    return Err(format!("unsupported positional argument: {pos}"));
                }
            }
            _ => return Err("unsupported argument".to_owned()),
        }
        idx += 1;
    }

    if let Some(manifest) = manifest_path {
        let out_dir = output_dir.ok_or("--output-dir is required with --manifest")?;
        run_manifest(
            &manifest,
            &out_dir,
            &directories,
            &extensions,
            format,
            ignore_syntax_errors,
            jobs,
        )?;
        return Ok(None);
    }

    let path = source_path.ok_or("missing SOURCE or --manifest")?;
    let ir = parse_file_with_options(&path, &directories, &extensions, format, ignore_syntax_errors)?;
    Ok(Some(ir))
}

enum ManifestOutcome {
    Parsed(PathBuf, PathBuf),
    Failed(PathBuf, String),
    Fatal(String),
}

fn process_manifest_entry(
    line_idx: usize,
    source: PathBuf,
    out_dir: &Path,
    directories: &[PathBuf],
    extensions: &[String],
    format: SourceFormat,
    ignore_syntax_errors: bool,
) -> ManifestOutcome {
    match parse_file_with_options(&source, directories, extensions, format, ignore_syntax_errors) {
        Ok(ir) => {
            let stem = source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("program");
            let dest = out_dir.join(format!("{line_idx:04}_{stem}.json"));
            let json_bytes = match serde_json::to_vec(&ir) {
                Ok(b) => b,
                Err(err) => return ManifestOutcome::Fatal(format!("failed to serialize IR: {err}")),
            };
            if let Err(err) = fs::write(&dest, json_bytes) {
                return ManifestOutcome::Fatal(format!(
                    "failed to write {}: {err}",
                    dest.display()
                ));
            }
            ManifestOutcome::Parsed(source, dest)
        }
        Err(err) => ManifestOutcome::Failed(source, err),
    }
}

fn run_manifest(
    manifest: &Path,
    out_dir: &Path,
    directories: &[PathBuf],
    extensions: &[String],
    format: SourceFormat,
    ignore_syntax_errors: bool,
    jobs: Option<usize>,
) -> Result<(), String> {
    let contents = fs::read_to_string(manifest)
        .map_err(|err| format!("failed to read manifest {}: {err}", manifest.display()))?;
    fs::create_dir_all(out_dir)
        .map_err(|err| format!("failed to create output dir {}: {err}", out_dir.display()))?;

    let entries: Vec<(usize, PathBuf)> = contents
        .lines()
        .enumerate()
        .filter_map(|(i, raw)| {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some((i, PathBuf::from(trimmed)))
            }
        })
        .collect();

    if entries.is_empty() {
        return Ok(());
    }

    let worker_count = jobs
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(std::num::NonZeroUsize::get)
                .unwrap_or(1)
        })
        .min(entries.len())
        .max(1);

    let outcomes: Vec<ManifestOutcome> = if worker_count == 1 {
        entries
            .into_iter()
            .map(|(line_idx, source)| {
                process_manifest_entry(
                    line_idx,
                    source,
                    out_dir,
                    directories,
                    extensions,
                    format,
                    ignore_syntax_errors,
                )
            })
            .collect()
    } else {
        let next_idx = AtomicUsize::new(0);
        let slots: Vec<Mutex<Option<ManifestOutcome>>> =
            (0..entries.len()).map(|_| Mutex::new(None)).collect();
        std::thread::scope(|scope| {
            for _ in 0..worker_count {
                scope.spawn(|| loop {
                    let pos = next_idx.fetch_add(1, Ordering::Relaxed);
                    if pos >= entries.len() {
                        break;
                    }
                    let (line_idx, ref source) = entries[pos];
                    let outcome = process_manifest_entry(
                        line_idx,
                        source.clone(),
                        out_dir,
                        directories,
                        extensions,
                        format,
                        ignore_syntax_errors,
                    );
                    if let Ok(mut guard) = slots[pos].lock() {
                        *guard = Some(outcome);
                    }
                });
            }
        });
        slots
            .into_iter()
            .filter_map(|slot| slot.into_inner().ok().flatten())
            .collect()
    };

    for outcome in outcomes {
        match outcome {
            ManifestOutcome::Parsed(source, dest) => {
                println!("PARSED: {}\t{}", source.display(), dest.display());
            }
            ManifestOutcome::Failed(source, err) => {
                eprintln!("ERROR: {}: {err}", source.display());
            }
            ManifestOutcome::Fatal(err) => return Err(err),
        }
    }
    Ok(())
}
