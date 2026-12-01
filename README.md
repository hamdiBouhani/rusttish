# Rusttish: Go-to-Rust learning project

A project-based path for an experienced Go developer who wants to become a
confident, independent Rust programmer. You'll extend a small log analyzer in
stages, learning Rust's ownership model and idioms by making real changes rather
than translating Go syntax line by line.

## What you'll build

`rusttish` is a command-line log analyzer. It reads a text file containing one
entry per line and prints a count for each log level.

```text
INFO: server started
WARN: retrying request
ERROR: request failed: connection refused
```

Run the working starter:

```powershell
cargo run -- sample.log
```

Check your work as you go:

```powershell
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Install Rust with [rustup](https://rustup.rs/) if `cargo` is not available.

## Types used by the starter

The CLI in `src/main.rs` and parser in `src/lib.rs` use these types. The CLI
source has line-by-line comments; this table explains the main types and why
they are useful.

| Type | Meaning in this project |
| --- | --- |
| `String` | Owns the UTF-8 contents read from the log file. The `input` variable keeps those bytes alive while parsed entries borrow from it. |
| `&str` | A borrowed view of text. `parse_entries` accepts `&str`, and each entry's message borrows part of that input rather than allocating another string. |
| `LogEntry<'a>` | One parsed log line. Its lifetime `'a` expresses that its borrowed message cannot outlive the input text it came from. |
| `Level` | An enum with the supported log levels: `Debug`, `Info`, `Warn`, and `Error`. An enum makes the set of possible values explicit. |
| `Vec<LogEntry<'_>>` | An owned, growable list of log entries. The entries are stored in the vector, but their message text is borrowed. `'_` asks Rust to infer the relevant lifetime. |
| `Summary` | A struct holding the total and per-level counts. A struct groups related named values into one result. |
| `usize` | An unsigned integer sized for the platform, used for collection lengths, counts, and line numbers. |
| `ParseError` | An enum describing why a log line could not be parsed, including its line number and (for unknown levels) the unexpected level text. |
| `Result<T, E>` | A value that is either `Ok(T)` for success or `Err(E)` for failure. `run` returns `Result<(), Box<dyn Error>>`, while the parser returns `Result<Vec<LogEntry<'_>>, ParseError>`. |
| `Box<dyn Error>` | An owned pointer to a value implementing the standard `Error` trait. `dyn Error` allows different error types to share one return type; `Box` stores that trait object behind a pointer. |
| `PathBuf` | An owned filesystem path that handles platform-specific path conventions. It is built from the command-line argument before reading the file. |
| `()` | Rust's unit type: it represents “no meaningful value.” Here it is the success value in `Result<(), Box<dyn Error>>`. |
| `Error` | A standard-library trait for error types. `ParseError` implements it so parsing errors can be displayed and propagated like other errors. |

## Learning path

Treat each stage as a small assignment. Read the relevant Rust Book chapters,
make the change yourself, run the tests, and write down what Rust guarantees
that Go would leave to convention or runtime behavior.

### 0. Get oriented

- Run the starter and its tests.
- Read `src/lib.rs` and `src/main.rs`; trace the input from file to summary.
- Use `cargo check`, `cargo test`, `cargo fmt`, and `cargo clippy`.
- Rust Book: chapters 1–3 (tooling, basic syntax, common concepts).

**Checkpoint:** explain what Cargo does, what `Result` represents, and why the
library and binary are separate.

### 1. Ownership, borrowing, and lifetimes

- Change the parser to accept `&str` input and return entries that borrow their
  message text; avoid allocating a new `String` per entry.
- Extract a helper that parses one line into a borrowed `LogEntry`; keep the
  line number available for error reporting in `parse_entries`.
- Make the compiler explain the lifetime relationship between input and output.
- Try returning a message reference after its source string goes out of scope;
  observe why Rust rejects it, then fix the ownership boundary.
- Compare Go's garbage-collected references with Rust's compile-time ownership
  and borrowing rules.
- Rust Book: chapters 4 and 10 (ownership, references, lifetimes).

**Checkpoint:** explain when `String` owns bytes, when `&str` borrows them, and
why this parser's output cannot outlive its input.

### 2. Types, enums, and error handling

- Add a `TRACE` level and update parsing, summaries, display, and tests.
- Add a strict mode that returns an error on malformed input and a lenient mode
  that records the line number and continues.
- Give parse errors enough context to tell a user which line needs fixing.
- Compare `Result<T, E>` and `Option<T>` with Go's `(value, error)` convention;
  practice propagating errors with `?` instead of panicking.
- Rust Book: chapters 6, 8, and 9 (enums, collections, error handling).

**Checkpoint:** callers must handle failure explicitly; malformed input must
never silently become a successful, empty report.

### 3. Traits, generics, and modules

- Move file reading behind a function that accepts any `BufRead`, not just a
  file path. Test it with `std::io::Cursor`.
- Add a `Display` implementation for the report and use it in the CLI.
- Split parsing, summary, and CLI concerns into modules when that makes their
  boundaries clearer.
- Compare Rust traits with Go interfaces: both describe behavior, but Rust can
  also use traits for static dispatch and compile-time generic constraints.
- Rust Book: chapters 7, 10, and 11 (modules, traits, generics, tests).

**Checkpoint:** the core parser can be tested without touching the filesystem,
and public APIs expose only the types callers need.

### 4. A polished CLI and real-world data

- Add subcommands or flags for filtering levels, choosing an output format, and
  showing help. Evaluate `clap` rather than hand-parsing arguments.
- Support JSON Lines input with `serde` and `serde_json`; keep the text format
  working.
- Add integration tests for the executable's arguments, output, and failures.
- Decide which errors belong to the library and which belong to the CLI.
- Rust Book: chapters 12 and 14 (command-line programs, Cargo and crates.io).

**Checkpoint:** invalid arguments and bad files produce useful messages and a
non-zero exit code; the library remains usable independently of the CLI.

### 5. Concurrency and async, where they fit

- Profile a large input before optimizing it. If parsing is CPU-bound, compare
  a sequential implementation with scoped threads or a data-parallel approach.
- Keep shared mutable state minimal; try message passing or per-thread summaries.
- Add async only if the project gains genuinely asynchronous I/O (for example,
  fetching logs over HTTP). Use Tokio for that stage, not just to make a local
  file reader look modern.
- Compare goroutines/channels with Rust threads/channels and `Send`/`Sync`.
- Rust Book: chapters 16 and 17 (threads, message passing, async basics).

**Checkpoint:** explain the bottleneck being addressed, how data is shared, and
what correctness tests guard the concurrent version.

### 6. Production habits

- Add property-based or fuzz tests for the parser and benchmark realistic input.
- Document public APIs and run `cargo doc --no-deps`.
- Add CI for formatting, linting, tests, and supported platforms.
- Review dependency choices, error messages, and the public API before a
  versioned release.
- Rust Book: revisit chapters relevant to your design; read the Rust API
  Guidelines and the documentation for crates you use.

**Checkpoint:** another developer can install, use, test, and extend the tool
from its documentation without needing to know its internals.

## Go-to-Rust mindset

| Go habit | Rust direction |
| --- | --- |
| Let the garbage collector manage object lifetimes | Decide who owns data; borrow it when ownership need not transfer |
| Return `(value, error)` | Return `Result<T, E>` and propagate or handle the error |
| Use `nil` for optional values | Model absence with `Option<T>` |
| Use interfaces for abstraction | Define traits; choose generic or dynamic dispatch intentionally |
| Share memory and synchronize access | Prefer ownership transfer and message passing; shared access is explicit |
| Add comments to describe constraints | Let types encode invariants, then document the API and non-obvious choices |

Don't try to learn every lifetime or concurrency feature up front. Start with
owned values and compiler-guided borrowing; introduce advanced features when a
real design problem calls for them.

## Suggested pace

At 5–7 focused hours a week, expect roughly 6–10 weeks. Move on when you can
complete a checkpoint and explain the design choices, not just when the
calendar says so. Experienced Go developers can move quickly through syntax;
spend the saved time on ownership, API design, and idiomatic error handling.
