# cobol-rs

A safe, JVM-free Rust port of the [ProLeap COBOL Parser](https://github.com/uwol/proleap-cobol-parser) providing both a **Rust SDK crate** (`cobolscope_parser`) and a **standalone CLI binary** (`cobolscope-parser`).

`cobol-rs` preprocesses COBOL-85/2002 source and copybooks (`FIXED`, `VARIABLE`, and `TANDEM` formats), parses with the pinned ProLeap ANTLR4 grammars (`SLL` with `LL` fallback), builds a typed Abstract Semantic Graph (ASG) with memory layout and symbol resolution, and emits canonical JSON IR v3 with exact physical source locations.

> [!NOTE]
> All handwritten code in `cobolscope-parser` enforces `#![forbid(unsafe_code)]` at both crate roots (`src/lib.rs`, `src/main.rs`). The standalone release binary runs with zero JVM or Rust runtime dependencies.

## Features

- **Full ProLeap Preprocessor & Source Maps**: Supports `FIXED`, `VARIABLE`, and `TANDEM` formats, multiline continuations, nested/repeated `COPY` and `COPY ... REPLACING`, `REPLACE`/`OFF`, compiler/listing directives (`CBL`, `PROCESS`, `EJECT`, `SKIP`, `TITLE`), `EXEC SQL` / `EXEC CICS` / `EXEC SQLIMS` normalization (including `EXEC SQL INCLUDE` expansion and built-in `SQLCA`/`SQLDA`), and exact physical origin mapping.
- **Authoritative ANTLR4 Parse Tree**: Uses the pinned ProLeap COBOL and preprocessor grammars (`antlr4rust` v0.6.0) with `SLL`-to-`LL` prediction fallback and both strict and tolerant syntax modes on a 16 MiB parser worker stack.
- **Typed ASG & Memory Layout**:
  - **Environment Division**: `FILE-CONTROL` (`SELECT`, `ASSIGN`, `ORGANIZATION`, `ACCESS MODE`, `FILE STATUS`, `RECORD KEY`, `RELATIVE KEY`, `ALTERNATE RECORD KEY`).
  - **Data Division (Step 1 & Step 2)**: `FILE`, `WORKING-STORAGE`, `LOCAL-STORAGE`, `LINKAGE`, `COMMUNICATION`, `REPORT`, `SCREEN`, and `DATABASE` sections; PIC/USAGE geometry (`DISPLAY`, `COMP`/`COMP-1..5`, `PACKED-DECIMAL`, `BINARY`, `POINTER`), `OCCURS` (fixed and `DEPENDING ON`), `REDEFINES`, `RENAMES` (level 66), level-88 condition values/intervals, `SIGN`, `JUSTIFIED`, `SYNCHRONIZED`, `BLANK WHEN ZERO`, and checked byte-offset arithmetic.
  - **Procedure Division**: Scoped symbol resolution (`OF`/`IN` qualification, level-88 condition names), typed ANTLR expression/call/refmod/literal walking (`expr.rs` + `TypedRoleExpr` with zero text-scanning shortcuts), full statement & nested-clause lowering (`MOVE`, `COMPUTE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `ALTER`, `CALL`, `SEARCH`, `STRING`, `UNSTRING`, `INSPECT`, `READ`, `WRITE`, `REWRITE`, `START`, `RECEIVE`, `EXEC`, and all generic COBOL verbs), control-flow successors/fallthroughs, and an independent graph auditor (`AsgAuditSummary`).
- **Dual Distribution (SDK + CLI)**: Embed directly in Rust applications via `cobolscope_parser`, or invoke the standalone `cobolscope-parser` executable from Python, Node, Go, or shell pipelines in single-file or collision-safe batch manifest mode.

## Workspace Layout

```text
cobol-rs/
├── Cargo.toml                  # Workspace root & cobolscope-parser crate (SDK + CLI)
├── crates/
│   └── cobol-grammar/          # Isolated crate for generated ANTLR4 Rust lexers/parsers
├── src/
│   ├── lib.rs                  # Public Rust SDK entry points & IR v3 assembly
│   ├── main.rs                 # Standalone CLI (single-file & --manifest batch mode)
│   ├── cobol_runner.rs         # SLL-to-LL ANTLR4 parser runner (strict & tolerant)
│   ├── preprocessor/           # Line reader, document listener, COPY/REPLACE, SourceMap
│   └── asg/                    # Environment, Data, Procedure, Expr, Symbols, Auditor
└── docs/
    ├── rust-parser-blueprint.md
    └── proleap-compatibility-inventory.md
```

Splitting the generated ANTLR parser into `crates/cobol-grammar` allows Cargo to compile and cache the grammar once, keeping incremental checks to ~2–3 seconds.

## CLI Usage

Build the standalone release binary:

```bash
cargo build --release
```

### Single-File Mode

Parses a COBOL file and writes canonical JSON IR v3 to `stdout`:

```bash
cobolscope-parser PROGRAM.cbl --format FIXED -I ./copybooks
```

Supported flags:

| Flag | Description |
| --- | --- |
| `--format <FIXED\|VARIABLE\|TANDEM>` | Source format (default: `FIXED`) |
| `-I <DIR>` | Add a copybook search directory (repeatable) |
| `--copybook-ext <EXT,...>` | Comma-separated copybook extensions (default: `cpy,cbl,cob,copy,inc,txt,`) |
| `--ignore-syntax-errors` | Enable tolerant recovery mode instead of failing on syntax errors |

### Batch Manifest Mode

Parses a UTF-8 newline-delimited manifest of COBOL source paths and writes collision-safe JSON IR v3 files into `--output-dir`:

```bash
cobolscope-parser --manifest files.txt FIXED --output-dir ./ir-out -I ./copybooks
```

## Rust SDK Usage

Add `cobolscope-parser` to your `Cargo.toml` (via path or Git dependency):

```toml
[dependencies]
cobolscope-parser = { git = "https://github.com/GoudaCouda/cobol-rs" }
```

### High-Level IR Extraction

```rust
use cobolscope_parser::{parse_file_with_config, ParseOptions, SourceFormat};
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
    println!("Paragraphs: {}", ir["paragraphs"].as_array().map_or(0, Vec::len));
    Ok(())
}
```

### Lower-Level Preprocessor & ASG Access

Both `cobolscope_parser::preprocessor` and `cobolscope_parser::asg` are public for tools that want direct access to expanded source maps, `DataDivisionAsg`, `ProcedureDivisionAsg`, `EnvironmentDivisionAsg`, `ExprCallsAsg`, or `AsgAuditSummary`.

> [!TIP]
> Deeply nested COBOL programs can exhaust the default 1 MiB Windows thread stack during ANTLR parsing. The CLI spawns a worker thread with a 16 MiB stack; Rust SDK callers parsing large enterprise files should do the same via `std::thread::Builder::new().stack_size(16 * 1024 * 1024)`.

## Benchmarks

Measured on Windows x64 across **5 independent fresh process runs** on a 6-program benchmark corpus (3 synthetic layout/graph fixtures + 3 IBM Bank of Z enterprise programs: `DELACC`, `GETCOMPY`, `XFRFUN`, `FIXED` format, fresh output directories, **6/6 exact decoded JSON IR match on every run**):

| Backend | 6-File Manifest Median | Median Peak Working Set | Artifact Size |
| --- | ---: | ---: | ---: |
| Java ProLeap (`-Xms2g -Xmx4g -XX:+UseG1GC`) | `737.76–833.79 ms` | `390.01–396.05 MiB` | `16.27 MiB` JAR (+ JVM) |
| **cobol-rs (ThinLTO release)** | **`344.73 ms` (2.42x faster)** | **`42.93 MiB` (9.23x lower)** | **`12.73 MiB` standalone `.exe`** |

Single-file cold start (median of 5 runs):

| Program | Java ProLeap | cobol-rs (ThinLTO) | Speedup |
| --- | ---: | ---: | ---: |
| `GETCOMPY.cbl` | `579.15 ms` | `52.28 ms` | **11.08x faster** |
| `XFRFUN.cbl` | `979.89 ms` | `295.71 ms` | **3.31x faster** |

## Testing & Verification

```bash
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
```

External differential parity was verified against the bundled Java ProLeap oracle across 73 parity tests (including 21 IBM Bank of Z programs) and a 50-file NIST COBOL 85 corpus sample. No proprietary or third-party COBOL corpora are bundled in this repository; all unit tests use minimal synthetic COBOL snippets.

## Regenerating the ANTLR4 Grammars

The generated Rust lexers and parsers in `crates/cobol-grammar/src/` are checked in for zero-Java builds. To regenerate them from the pinned ProLeap fork (`16cfafcb44d07b66e253fab5da47da9cd303d98f`) using the [ANTLR4 Rust generator v0.6.0](https://github.com/antlr4rust/antlr4/releases/tag/v0.6.0):

```bash
java -jar antlr4-4.8-2-SNAPSHOT-complete.jar -Dlanguage=Rust -Xexact-output-dir \
  -o crates/cobol-grammar/src Cobol.g4 CobolPreprocessor.g4
```

See [docs/rust-parser-blueprint.md](docs/rust-parser-blueprint.md) and [docs/proleap-compatibility-inventory.md](docs/proleap-compatibility-inventory.md) for the full architecture, compatibility inventory, and design trade-offs.

## Credits & Acknowledgements

- **[ProLeap COBOL Parser](https://github.com/uwol/proleap-cobol-parser)** by Ulrich Wolffgang (MIT License) — original ANTLR4 COBOL-85/2002 and preprocessor grammars, preprocessor design, and ASG architecture.
- **[ANTLR 4](https://github.com/antlr/antlr4)** and **[antlr4rust](https://github.com/antlr4rust/antlr4)** (BSD-3-Clause License) — Rust parser generator and runtime (`v0.6.0`).
- **[Serde](https://github.com/serde-rs/serde)** & **[serde_json](https://github.com/serde-rs/json)** (MIT / Apache-2.0) — canonical JSON IR v3 serialization.
- External parity verification referenced the open-source [IBM CICS Banking Sample Application ("Bank of Z")](https://github.com/cicsdev/cics-banking-sample-application-cbsa) (EPL-2.0) and the Public Domain NIST COBOL 85 Compiler Validation System (`nistcobol85`).

See [LICENSE](LICENSE) and [NOTICE](NOTICE) for full licensing and attribution details.
