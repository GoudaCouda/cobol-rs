# cobol-rs

A fast, safe Rust COBOL-85/2002 parser, preprocessor, typed Abstract Semantic Graph (ASG) builder, and JSON IR emitter — available as both a **Rust SDK** (`cobol_rs`) and a **standalone CLI** (`cobol-rs`).

> [!NOTE]
> All handwritten code enforces `#![forbid(unsafe_code)]` at both crate roots (`src/lib.rs`, `src/main.rs`).

## Overview

- **Preprocessor & Source Maps**: Handles `FIXED`, `VARIABLE`, and `TANDEM` formats, multiline continuations, `COPY` / `REPLACING`, `REPLACE`, compiler directives, embedded `EXEC SQL` / `EXEC CICS` / `EXEC SQLIMS` blocks, and exact physical source-location mapping.
- **Parser & Semantic Graph**: Parses full COBOL programs with `SLL`-to-`LL` prediction fallback and strict or tolerant error modes, lowering Environment, Data, and Procedure Divisions into a typed ASG with memory-offset layout, scoped symbol resolution, control-flow analysis, and graph auditing.
- **SDK & CLI**: Embed directly in Rust applications via `cobol_rs`, or invoke the standalone `cobol-rs` executable in single-file or batch manifest mode.

## CLI Usage

Build the release binary:

```bash
cargo build --release
```

### Single-File Mode

Parses a COBOL file and writes canonical JSON IR to `stdout`:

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

### Parsing to JSON IR

```rust
use cobol_rs::{parse_file_with_config, ParseOptions, SourceFormat};
use std::path::{Path, PathBuf};

fn main() -> Result<(), String> {
    let options = ParseOptions {
        format: SourceFormat::Fixed,
        copybook_dirs: vec![PathBuf::from("./copybooks")],
        ignore_syntax_errors: false,
        ..ParseOptions::default()
    };

    let ir = parse_file_with_config(Path::new("PROGRAM.cbl"), &options)?;
    println!("Program ID: {}", ir["programId"]);
    Ok(())
}
```

### Direct Preprocessor & ASG Access

Both `cobol_rs::preprocessor` and `cobol_rs::asg` are public for tooling that needs direct access to expanded source maps, division ASGs, typed expression calls, or semantic audit summaries.

> [!TIP]
> Deeply nested COBOL programs can exceed the default 1 MiB thread stack on Windows. The CLI uses a 16 MiB worker stack; Rust SDK callers parsing large enterprise files should spawn a thread with `std::thread::Builder::new().stack_size(16 * 1024 * 1024)`.

## Workspace Layout

```text
cobol-rs/
├── Cargo.toml              # Workspace root & cobol-rs crate (SDK + CLI)
├── crates/
│   └── cobol-grammar/      # Isolated crate for generated ANTLR4 lexers/parsers
└── src/
    ├── lib.rs              # Public Rust SDK entry points & IR emission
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

## Acknowledgements

- **[ProLeap COBOL Parser](https://github.com/uwol/proleap-cobol-parser)** by Ulrich Wolffgang (MIT License) — original ANTLR4 COBOL-85/2002 and preprocessor grammars and ASG architecture.
- **[ANTLR 4](https://github.com/antlr/antlr4)** and **[antlr4rust](https://github.com/antlr4rust/antlr4)** (BSD-3-Clause License) — parser generator and Rust runtime.
- **[Serde](https://github.com/serde-rs/serde)** & **[serde_json](https://github.com/serde-rs/json)** (MIT / Apache-2.0) — JSON serialization.

See [LICENSE](LICENSE) and [NOTICE](NOTICE) for full licensing and attribution details.
