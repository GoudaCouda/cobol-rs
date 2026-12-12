#![forbid(unsafe_code)]

use cobolscope_parser::{parse_file_with_options, SourceFormat};
use serde_json::Value;
use std::{env, path::PathBuf, process::ExitCode};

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
        Ok(ir) => {
            println!("{ir}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<Value, String> {
    let mut args = env::args_os().skip(1);
    let path = PathBuf::from(
        args.next()
            .ok_or("usage: cobolscope-parser SOURCE [--format FIXED|VARIABLE|TANDEM] [-I DIR] [--copybook-ext EXT,...] [--ignore-syntax-errors]")?,
    );
    let mut format = SourceFormat::Fixed;
    let mut ignore_syntax_errors = false;
    let mut directories = Vec::new();
    let mut extensions: Vec<String> = vec!["cpy", "cbl", "cob", "copy", "inc", "txt", ""]
        .into_iter()
        .map(str::to_owned)
        .collect();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--format") => {
                let value = args.next().ok_or("expected format after --format")?;
                let value = value.to_str().ok_or("invalid format encoding")?;
                format = SourceFormat::from_arg(value)?;
            }
            Some("--ignore-syntax-errors") => ignore_syntax_errors = true,
            Some("-I") => directories.push(PathBuf::from(
                args.next().ok_or("expected a directory after -I")?,
            )),
            Some("--copybook-ext") => {
                let value = args.next().ok_or("expected a list after --copybook-ext")?;
                extensions = value
                    .to_str()
                    .ok_or("invalid extension encoding")?
                    .split(',')
                    .map(|ext| ext.trim().trim_start_matches('.').to_owned())
                    .collect();
            }
            _ => return Err("unsupported argument".to_owned()),
        }
    }
    parse_file_with_options(&path, &directories, &extensions, format, ignore_syntax_errors)
}
