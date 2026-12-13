# cobol-rs

A fast, safe Rust COBOL-85/2002 parser, preprocessor, typed Abstract Semantic Graph (ASG) builder, and JSON IR emitter — available as both a **Rust SDK** (`cobol_rs`) and a **standalone CLI** (`cobol-rs`).

## Overview

- **Copybooks & Preprocessing**: Full support for copybooks (`COPY`, `COPY ... REPLACING`, nested and repeated copybooks, and `EXEC SQL INCLUDE`) with configurable search directories and extensions, plus `FIXED`, `VARIABLE`, and `TANDEM` formats, multiline continuations, `REPLACE`, compiler directives, embedded `EXEC` blocks, and exact physical source-location mapping.
- **Typed ASG & Analysis**: Lowers Environment, Data, and Procedure Divisions into a typed ASG with memory-offset layout, scoped symbol resolution, control-flow analysis, and graph auditing.
- **SDK & CLI**: Embed directly in Rust applications via `cobol_rs`, or invoke the standalone `cobol-rs` executable in single-file or batch manifest mode.

## CLI Usage

Build the release binary:

```bash
cargo build --release
```

### Single-File Mode

Parses a COBOL program (resolving copybooks from `-I`) and writes canonical JSON IR to `stdout`:

```bash
cobol-rs PROGRAM.cbl --format FIXED -I ./copybooks
```

| Flag | Description |
| --- | --- |
| `--format <FIXED\|VARIABLE\|TANDEM>` | Source format (default: `FIXED`) |
| `-I <DIR>` | Add a copybook search directory (repeatable) |
| `--copybook-ext <EXT,...>` | Comma-separated copybook extensions (default: `cpy,cbl,cob,copy,inc,txt,`) |
| `--ignore-syntax-errors` | Enable tolerant error recovery |

### Batch Manifest Mode

Parses a newline-delimited manifest of COBOL files and writes collision-safe JSON IR files into `--output-dir`:

```bash
cobol-rs --manifest files.txt FIXED --output-dir ./ir-out -I ./copybooks
```

## Rust SDK Usage

Add `cobol-rs` to your `Cargo.toml`:

```toml
[dependencies]
cobol-rs = { git = "https://github.com/GoudaCouda/cobol-rs" }
```

### Walking the Typed ASG

Use `analyze_file` to preprocess copybooks, parse the program, and walk the Environment, Data, and Procedure Division ASGs directly:

```rust
use cobol_rs::{analyze_file, ParseOptions, SourceFormat};
use std::path::{Path, PathBuf};

fn main() -> Result<(), String> {
    let options = ParseOptions {
        format: SourceFormat::Fixed,
        copybook_dirs: vec![PathBuf::from("./copybooks")],
        ..ParseOptions::default()
    };

    let program = analyze_file(Path::new("PROGRAM.cbl"), &options)?;
    println!("Program: {}", program.program_id);

    // Walk FILE-CONTROL entries
    for fc in &program.environment.file_controls {
        println!("  SELECT {} (status: {:?})", fc.select_name, fc.file_status_var);
    }

    // Walk Working-Storage data items
    for &root_id in &program.data.working_storage_roots {
        let entry = &program.data.entries[root_id];
        println!("  {:02} {} {:?}", entry.level, entry.name, entry.pic);
    }

    // Walk Procedure Division paragraphs and statements
    for para in &program.procedure.paragraphs {
        println!("  Paragraph {} ({} statements)", para.name, para.statements.len());
        for stmt in &para.statements {
            println!("    [{}] {}", stmt.stmt_type, stmt.raw_text);
        }
    }

    Ok(())
}
```

### Parsing Directly to JSON IR

Use `parse_file_with_config` to emit the full canonical JSON IR (including computed byte layouts, resolved field IDs, control-flow successors, and ASG audit summary):

```rust
use cobol_rs::{parse_file_with_config, ParseOptions, SourceFormat};
use std::path::{Path, PathBuf};

fn main() -> Result<(), String> {
    let options = ParseOptions {
        format: SourceFormat::Fixed,
        copybook_dirs: vec![PathBuf::from("./copybooks")],
        ..ParseOptions::default()
    };

    let ir = parse_file_with_config(Path::new("PROGRAM.cbl"), &options)?;
    println!("Program ID: {}", ir["programId"]);
    Ok(())
}
```

## Workspace Layout

```text
cobol-rs/
├── Cargo.toml              # Workspace root & cobol-rs crate (SDK + CLI)
├── crates/
│   └── cobol-grammar/      # Isolated crate for generated ANTLR4 lexers/parsers
└── src/
    ├── lib.rs              # Public Rust SDK (analyze_file, parse_file_with_config)
    ├── main.rs             # Standalone CLI (single-file & batch manifest)
    ├── cobol_runner.rs     # SLL-to-LL parser runner (strict & tolerant)
    ├── preprocessor/       # Line reader, COPY/REPLACE, directives, SourceMap
    └── asg/                # Environment, Data, Procedure, Expr, Symbols, Auditor
```

## Development

```bash
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
```

## Projects Using cobol-rs

- **[CobolScope](https://github.com/GoudaCouda/cobolscope)** — COBOL static analysis, data dictionary, record-layout, and control-flow exploration tool.

## Acknowledgements

- **[ProLeap COBOL Parser](https://github.com/uwol/proleap-cobol-parser)** by Ulrich Wolffgang (MIT License) — huge credit for the COBOL-85/2002 and COBOL preprocessor ANTLR4 grammars (`Cobol.g4`, `CobolPreprocessor.g4`) and the ASG architecture that this project is built on.
- **[ANTLR 4](https://github.com/antlr/antlr4)** and **[antlr4rust](https://github.com/antlr4rust/antlr4)** (BSD-3-Clause License) — parser generator and Rust runtime.
- **[Serde](https://github.com/serde-rs/serde)** & **[serde_json](https://github.com/serde-rs/json)** (MIT / Apache-2.0) — JSON serialization.

See [LICENSE](LICENSE) and [NOTICE](NOTICE) for full licensing and attribution details.
