#![forbid(unsafe_code)]

use cobolscope_parser::{parse_file_with_options, SourceFormat};
use serde_json::Value;
use std::{
    env,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn main() -> ExitCode {
    let result = std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(run)
        .map_err(|error| error.to_string())
        .and_then(|thread| {
            thread
                .join()
                .map_err(|_| "parser thread panicked".to_owned())
        })
        .and_then(|result| result);
    match result {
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
            "usage: cobolscope-parser SOURCE [--format FIXED|VARIABLE|TANDEM] [-I DIR] [--copybook-ext EXT,...] [--ignore-syntax-errors] | --manifest FILE --output-dir DIR ..."
                .to_owned(),
        );
    }

    let mut manifest_path: Option<PathBuf> = None;
    let mut output_dir: Option<PathBuf> = None;
    let mut source_path: Option<PathBuf> = None;
    let mut format = SourceFormat::Fixed;
    let mut ignore_syntax_errors = false;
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
        )?;
        return Ok(None);
    }

    let path = source_path.ok_or("missing SOURCE or --manifest")?;
    let ir = parse_file_with_options(&path, &directories, &extensions, format, ignore_syntax_errors)?;
    Ok(Some(ir))
}

fn run_manifest(
    manifest: &Path,
    out_dir: &Path,
    directories: &[PathBuf],
    extensions: &[String],
    format: SourceFormat,
    ignore_syntax_errors: bool,
) -> Result<(), String> {
    let contents = fs::read_to_string(manifest)
        .map_err(|err| format!("failed to read manifest {}: {err}", manifest.display()))?;
    fs::create_dir_all(out_dir)
        .map_err(|err| format!("failed to create output dir {}: {err}", out_dir.display()))?;
    for (i, raw_line) in contents.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let source = PathBuf::from(trimmed);
        match parse_file_with_options(&source, directories, extensions, format, ignore_syntax_errors) {
            Ok(ir) => {
                let stem = source
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("program");
                let dest = out_dir.join(format!("{i:04}_{stem}.json"));
                let json_bytes = serde_json::to_vec(&ir)
                    .map_err(|err| format!("failed to serialize IR: {err}"))?;
                fs::write(&dest, json_bytes)
                    .map_err(|err| format!("failed to write {}: {err}", dest.display()))?;
                println!("PARSED: {}\t{}", source.display(), dest.display());
            }
            Err(err) => {
                eprintln!("ERROR: {}: {err}", source.display());
            }
        }
    }
    Ok(())
}
