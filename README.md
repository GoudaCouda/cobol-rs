# Experimental native COBOL parser

The opt-in executable reads an ASCII fixed-format COBOL subset and emits JSON IR v3 with source locations. It supports working, local, and linkage storage, including implicit BY REFERENCE parameters in a simple `PROCEDURE DIVISION USING` header. The procedure subset includes `MOVE`, `DISPLAY`, named sections, paragraph or section `PERFORM`, paragraph ranges with `PERFORM THRU`, direct `GO TO`, and computed `GO TO ... DEPENDING ON`, explicit nested `IF`/`ELSE`/`END-IF`, `STOP RUN`, `GOBACK`, and `EXIT`.

Supported layouts include DISPLAY, packed and binary numeric fields, floating-point fields and pointers without a picture, `FILLER`, groups, fixed `OCCURS`, preceding-sibling `REDEFINES`, level-88 discrete values, and level-66 `RENAMES` of unique fields within the preceding record. Data names resolve case-insensitively and retain their spelling in the IR. Numeric pictures support `S`, `9`, and implied decimal `V`; text pictures support `X` and `A`. Both accept repetition counts. Variable-length arrays, edited pictures, and level-88 ranges remain outside the slice.

Operands can use `OF` or `IN` to qualify fields with enclosing groups. The parser requires a unique match. The IF subset supports simple comparisons and level-88 conditions. An IF branch must end explicitly. Paragraph headers start in Area A. Computed transfers accept a field selector and can span more deeply indented lines. Procedure-level `EXEC SQL`, `EXEC CICS`, and `EXEC SQLIMS` preserve payloads and locations for the existing analyzers. Blocks must end at `END-EXEC` on their final line. The file subset supports simple FILE-CONTROL SELECT with ASSIGN and optional FILE STATUS, FD records, and declarative USE handlers for declared files. Alternate ENTRY statements accept implicit by-reference linkage arguments. Data-division `EXEC SQL` preserves declarations and expands matching `INCLUDE` members in the configured copybook directories. Missing members and the built-ins `SQLCA` and `SQLDA` remain declarations at the caller. Other file clauses and procedure-level `EXEC SQL INCLUDE` remain outside the slice.

Copybooks in working, local, and linkage storage can be nested and repeated. The parser joins adjacent fixed-format hyphen continuations for split tokens and open quoted literals. It supports one bare-word, quoted-word, or `==word==` replacement pair per COPY directive, including directives split across ordinary lines. Replacement follows ProLeap's case-sensitive substring behavior on the expanded text. Continued IR spans use ProLeap's convention of anchoring the logical line to its first physical line and retaining columns in the joined text.

Leading compiler directives cover the Bank of Z `CBL CICS(...)`, `CBL SQL`, and `PROCESS` option forms. Identification comment entries and basic computer declarations are also supported.

## Build

Generate Rust sources during development using the pinned [ANTLR Rust generator v0.6.0](https://github.com/antlr4rust/antlr4/releases/tag/v0.6.0). Use the [CobolScope ProLeap fork revision](https://github.com/GoudaCouda/proleap-cobol-parser/commit/16cfafcb44d07b66e253fab5da47da9cd303d98f). Its generated Java lexer and parser automata match the bundled JAR for both grammars. The following commands extract the grammar files from a local `proleap-cobol-parser` Git checkout and generate Rust sources without switching its branch. The checkout needs that commit and the generator JAR must be available locally.

```powershell
$revision = '16cfafcb44d07b66e253fab5da47da9cd303d98f'
$grammarPath = 'src/main/antlr4/io/proleap/cobol'
$archive = Join-Path (Get-Location).Path 'build/proleap-grammars.zip'
New-Item -ItemType Directory -Force build | Out-Null
git -C proleap-cobol-parser archive --format=zip --output=$archive $revision "$grammarPath/Cobol.g4" "$grammarPath/CobolPreprocessor.g4"
if ($LASTEXITCODE) { throw 'Could not extract the pinned ProLeap grammars' }
Expand-Archive -LiteralPath $archive -DestinationPath build/proleap-grammars -Force
$grammar = "build/proleap-grammars/$grammarPath"
java -jar <generator-jar> -Dlanguage=Rust -Xexact-output-dir -o rust-parser/src/grammar "$grammar/Cobol.g4"
if ($LASTEXITCODE) { throw 'Rust COBOL grammar generation failed' }
cargo build --locked --release --manifest-path rust-parser/Cargo.toml
```

The standalone binary runs without Java or Cargo. For Windows, invoke CobolScope from an existing Python installation:

```powershell
python -m cobolscope.cli tests/grammar_probe/fixtures/NATIVE-SLICE.cbl --native-parser rust-parser/target/release/cobolscope-parser.exe -I tests/grammar_probe/fixtures
```

Use the same flag when passing a folder. The opt-in Python adapter runs each source in its own process, publishes successful batch IR under distinct names, and bypasses the Java IR cache. Java remains the default.

## Verify

Set `COBOLSCOPE_TEST_NATIVE_PARSER` to the built executable to run the differential tests. They compare the decoded IR against the Java oracle and exercise the Python CLI with an empty `PATH`.

```powershell
$env:COBOLSCOPE_TEST_NATIVE_PARSER = (Resolve-Path rust-parser/target/release/cobolscope-parser.exe).Path
pytest tests/test_native_parser.py
```
