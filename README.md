# cobol-rs

**cobol-rs** is a fast, memory-safe Rust COBOL-85/2002 preprocessor, ANTLR4 parser, typed Abstract Semantic Graph (ASG) builder, and JSON IR emitter — available as a **Rust SDK** (`cobol_rs`), a **standalone CLI** (`cobol-rs`), and a **`wasm32-unknown-unknown` WebAssembly module** (`cobol_rs.wasm`).

> Looking for an **end-to-end documentation portal and visualizer**? Check out [**CobolScope**](https://github.com/GoudaCouda/cobolscope) — built on `cobol-rs` to generate interactive procedure call graphs, Level 3 flowcharts, binary memory dictionaries, dead-code reachability reports, and JCL pipeline portals ([live browser demo](https://goudacouda.github.io/cobolscope/)).

## Features

- **Copybooks & Preprocessing**: Full support for copybooks (`COPY`, `COPY ... REPLACING`, nested and repeated copybooks, and `EXEC SQL INCLUDE`) with configurable search directories and in-memory copybook resolution, plus `FIXED`, `VARIABLE`, and `TANDEM` formats, multiline continuations, `REPLACE`, compiler directives, embedded `EXEC` blocks, and exact physical source-location mapping.
- **Typed ASG & Analysis**: Lowers Environment, Data, and Procedure Divisions into a typed ASG with memory-offset layout, scoped symbol resolution, control-flow analysis, and graph auditing.
- **SDK, CLI & WebAssembly (`wasm32`)**: Embed directly in Rust via `cobol_rs`, invoke the standalone `cobol-rs` executable in single-file or batch `--manifest` mode, or compile with `--features wasm` for zero-backend browser parsing (`parse_cobol`).

## Installation

### Standalone CLI

```bash
cargo install --git https://github.com/GoudaCouda/cobol-rs
```

Or build from a local clone:

```bash
cargo build --release
```

### Rust SDK

Add `cobol-rs` to your `Cargo.toml`:

```toml
[dependencies]
cobol-rs = { git = "https://github.com/GoudaCouda/cobol-rs" }
```

## Usage

### CLI Usage

#### Single-File Mode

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
| `-j, --jobs <N>` | Number of parallel workers in `--manifest` mode (defaults to CPU count) |

#### Batch Manifest Mode

Parses a newline-delimited manifest of COBOL files and writes collision-safe JSON IR files into `--output-dir`:

```bash
cobol-rs --manifest files.txt FIXED --output-dir ./ir-out -I ./copybooks
```

### Rust SDK Usage

#### Walking the Typed ASG

Use `analyze_file` (or `analyze_str` for in-memory source) with `AsgVisitor` and `walk_program` to traverse the Environment, Data, and Procedure Divisions exhaustively:

```rust
use cobol_rs::{analyze_file, walk_program, AsgVisitor, ParseOptions};
use cobol_rs::asg::{
    data::{DataDivisionAsg, DataEntry},
    environment::FileControlEntryAsg,
    procedure::ParagraphAsg,
    statement_asg::StatementAsg,
};
use std::path::{Path, PathBuf};

struct SummaryVisitor;

impl AsgVisitor for SummaryVisitor {
    fn visit_file_control(&mut self, fc: &FileControlEntryAsg) {
        println!("SELECT {} (status: {:?})", fc.select_name, fc.file_status_var);
    }

    fn visit_data_entry(&mut self, _data: &DataDivisionAsg, entry: &DataEntry) {
        if let Some(name) = &entry.name {
            println!("  {:?} {}", entry.level, name);
        }
    }

    fn visit_paragraph(&mut self, para: &ParagraphAsg) {
        println!("Paragraph {} ({} statements)", para.name, para.statements.len());
    }

    fn visit_statement(&mut self, stmt: &StatementAsg) {
        println!("  [{}] {}", stmt.stmt_type, stmt.raw_text);
    }
}

fn main() -> Result<(), String> {
    let options = ParseOptions {
        copybook_dirs: vec![PathBuf::from("./copybooks")],
        ..ParseOptions::default()
    };

    let program = analyze_file(Path::new("PROGRAM.cbl"), &options)?;
    walk_program(&program, &mut SummaryVisitor);
    Ok(())
}
```

#### In-Memory Parsing & Virtual Copybooks

Use `parse_str` / `analyze_str` with `MemoryCopybookResolver` (or implement `CopybookResolver`) to parse COBOL without touching the filesystem:

```rust
use cobol_rs::{parse_str, MemoryCopybookResolver, ParseOptions};
use std::sync::Arc;

let mut resolver = MemoryCopybookResolver::new();
resolver.insert("ACCTCOPY", "ACCTCOPY.cpy", "       01 WS-ACCT-ID PIC X(8).\n");

let options = ParseOptions {
    copybook_resolver: Some(Arc::new(resolver)),
    ..ParseOptions::default()
};

let ir = parse_str(source_text, "PROGRAM.cbl", &options)?;
```

#### Parsing Directly to JSON IR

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
