# xsv Polish Journal

This is the work journal for the `bindles/xsv-polish` branch of the
`Bindles/xsv` fork. It records what was changed, why it was changed, and how it
was checked. It is not a release announcement, and it is not maintained by the
upstream author.

The branch keeps the original `xsv` command design and data model. The work
below is a sequence of small, test-covered fixes: command behavior, test
infrastructure, data safety, error handling, documentation and project
metadata.

All work is on the fork. Upstream `BurntSushi/xsv` remains unmaintained.

## 2026-12-08 — Complete documentation pass

The README was replaced with a complete user reference. It now covers:

- the project's purpose, design rules and current maintenance status;
- installation from this branch, Cargo, package managers and source builds;
- the required Rust version and the actual test platform;
- a tested quick start with real command output;
- CSV, header, stdin/stdout, delimiter and selector rules;
- index behavior, invalidation and the commands that use indexes;
- parallel job behavior and worker error reporting;
- error and exit-code behavior;
- every command, every documented option and its default, with examples;
- memory, index and parallelism notes for each command;
- the input/output identity guard and all of its cases;
- compatibility, testing, limitations and license information.

The command details were checked against each command's `USAGE` string and the
implementation. The quick-start output was produced by the built binary, not
written from memory.

This journal was added as the long-form record of the work. It records the
defect, the change, the regression test and the final checks for each pass.

The first documentation review found three output-format descriptions that
said "tab" where the commands use space-aligned display output. Those claims
were corrected for `flatten`, `headers` and `table`. The review also found that
the command overview omitted `help`; a full `help` section was added. A commit
ledger was added so each entry can be traced to the branch history.

A second review found the stats note on empty values was too broad:
`cardinality` counts empty values, and `mode` includes them too. A blank mode
means the empty value is the mode; `N/A` means the most frequent values are
tied. The wording now matches the binary. A focused stats test covers a blank
mode with a non-empty column and a tie, and a test compares the option flags
documented for each command with the flags in its `--help` output.

The documentation check is part of the integration suite. It reads
`README.md` from the crate root, extracts the flags in each `xsv <command>`
section, runs `<command> --help`, and fails if either side has a flag the other
does not. This catches missing, renamed or undocumented command options.

No command behavior changed in the documentation pass.

## 2026-12-08 — Output safety pass

### The output-safety problem

Commands opened the `-o` writer before reading the input. If the output path
was the input path, the writer truncated the input. `fmt` and `select` could
then exit successfully with an empty file. The same class of problem existed
for generated output names:

- `split` could write a chunk named after the input.
- `partition` could sanitize a key to the input filename.
- A hard link to the input bypassed a path-string comparison.
- Path aliases and symbolic links needed the same protection.

### The output-safety change

A shared check was added in `src/util.rs`:

- `check_output_path` for one input;
- `check_output_paths` for commands with several inputs;
- file identity is compared with the `same-file` crate, not just path strings;
- exact path strings are rejected before any filesystem work;
- path aliases, symbolic links and hard links are caught by file identity;
- standard input and standard output (`-`) are skipped;
- the caller receives an error before a writer is opened.

The guard is called from every command with `-o`:

`fmt`, `input`, `select`, `search`, `slice`, `sort`, `sample`, `stats`,
`frequency`, `table`, `fixlengths`, `reverse`, `index`, `cat` (all inputs) and
`join` (both inputs).

`split::new_writer` checks each generated chunk path against the input.
`partition::WriterGenerator::writer` checks each generated partition path before
opening it.

The error is:

```text
input and output are the same file: <path>
```

It is raised before truncation, so the input remains intact.

### Tests and checks

Added regression tests:

- `fmt_same_input_and_output`: equal paths fail and the input survives.
- `fmt_output_file`: normal `-o` output still works.
- `fmt_hard_link_input_and_output`: a hard link to the input is rejected and
  the input survives. The test removes any link left by an earlier run first,
  so it can run repeatedly.
- `split_does_not_overwrite_input`: splitting an input named `0.csv` fails and
  the input is unchanged.
- `partition_does_not_overwrite_input`: a partition key that produces the input
  filename fails and the input is unchanged.

Manual checks with the built binary:

```text
fmt -o in.csv in.csv             exit 1, input intact
select 1 -o in.csv in.csv        exit 1, input intact
cat rows -o in.csv in.csv        exit 1, input intact
index -o in.csv in.csv           exit 1, input intact
fmt -o hard.csv in.csv           exit 1, both links intact
split --size 1 . 0.csv           exit 1, 0.csv intact
partition key . foo.csv          exit 1, foo.csv intact
normal split                      exit 0, chunks created
normal partition                  exit 0, partition files created
fmt -o out.csv in.csv             exit 0
fmt -o - in.csv                   exit 0, stdout
```

The guard is a safety check, not a transaction. A later CSV or I/O error can
still leave a partially written output file.

## 2026-12-08 — Parallel worker error pass

### The parallel-worker problem

`split`, `stats` and `frequency` used `unwrap()` inside worker threads and
ignored some receive results. A failed chunk could panic a worker thread, or the
command could merge an empty result and report success with missing output.

### The parallel-worker change

Each worker now returns a `Result` over the channel:

- `split` sends `Result<(), String>`;
- `stats` sends `Result<Vec<Stats>, String>`;
- `frequency` sends `Result<FTables, String>`;
- the main thread drains every worker;
- the first error is returned;
- successful chunks are merged only after all workers report.

This keeps the existing parallel success paths and removes the silent-failure
class. The worker plumbing is still local to each command; no command behavior
other than error reporting changed.

### Verification

The indexed parallel paths remained covered by the existing property and
command tests. The full suite passed after the change. A test that forces a
worker failure was not added because the failure is a filesystem race between
the outer index open and the worker index open; the successful parallel paths
and the error propagation code were reviewed directly.

## 2026-12-08 — Command correctness pass

### `headers --intersect`

The intersection path kept the first file's headers and then appended later
files' headers in the non-intersection branch. The result was not an
intersection. It now retains only names present in every input, removes
duplicates and preserves first-file order. Tests cover two inputs with one
shared name and disjoint inputs.

### `join --cross`

The selection-width check ran even for cross joins, so a cross join with
different key widths failed even though key matching is not used. The check is
now skipped for `--cross`; a regression test uses different-width selections.

### `sample`

Two defects were fixed:

1. `--seed` was ignored by the indexed random-access path. Seeded runs were not
   reproducible when an index existed.
2. Indexed sampling read every record into memory when the sample was small.

The seeded random-access path now uses the same seeded RNG, and the indexed path
selects distinct row offsets and reads only those records. Memory is
proportional to the sample. A test checks that two seeded indexed runs produce
the same output.

The reservoir path keeps memory proportional to the sample and visits every
record, as documented.

### `sort -N`

NaN values had no defined ordering and could make the comparator inconsistent.
NaN now sorts after numbers in ascending order and before numbers in reverse
order; NaN compared with NaN is equal. A regression test sorts NaN, finite
numbers and infinity.

### `select`

Three edge cases were fixed:

- Empty CSV data now gives a clear error when a selection needs columns, instead
  of a low-level message.
- A doubled quote in a quoted header name is handled as an escaped quote, so
  names such as `He said ""hello""` resolve correctly.
- Selecting from `-` with empty data no longer panics; it reports the no-column
  condition.

Regression tests cover empty data, `-` and doubled quotes.

### `slice`

A start at or past the end returned an error or could underflow the take
length. It now returns an empty result with the header. A length that overflows
the range is reported as an error instead of panicking. Tests cover a start past
the end and an overflowing length.

### Error and index fixes

- `Config` preserved the real I/O error kind instead of rewriting it to
  `NotFound`. Missing files and other failures now report accurately.
- `index` flushes its buffered writer before returning, so a failed final write
  is visible.
- `idx_path` appends `.idx` to the OS string, so non-UTF-8 input paths do not
  fail conversion.
- Regex compile errors use the regex crate's `Display` text instead of leaving
  a low-level debug representation.

### Tests

New or updated tests cover intersection, cross widths, seeded sampling, NaN
sorting, empty selection, doubled quotes, `-` with empty data, slice bounds,
overflow, invalid regex text and missing-file text.

## 2026-12-08 — Test harness and dependency pass

### The problem

`quickcheck 0.7` pulled in an old `rand` that aborted the test suite on Windows
with a misaligned pointer dereference in `rand_core`. The old test helpers also
used unsafe `transmute` conversions.

### The change

- Updated `quickcheck` to 1.1 and the test code to its current RNG API.
- Replaced the unsafe test conversions with safe conversions.
- Replaced a boxed iterator conversion with `Box<dyn Iterator>`.
- Used `AtomicUsize::new(0)` for the test counter.
- Replaced the deprecated `gen` method with `rng`.
- Bounded the generated `fixlengths` length with a modulo, so a property test
  cannot ask for an enormous record.
- Updated `serde` and `serde_derive`; the old derive chain used `syn 0.14`,
  which is future-incompatible and produced non-local impl warnings.
- Named the anonymous parameter in the test `Csv` trait, which removes the last
  compiler warning from the test build.

This made the suite runnable on Windows. The suite reached 426 tests after the
harness fixes, then 444, then 449 with the later regression tests, then 450
with the README/help consistency test, then 451 with the empty-value stats
test.

## 2026-12-08 — Project selection and baseline

`xsv` was chosen because it is a real Rust CLI with many small, user-visible
defects, it builds with a current toolchain, and it does not require a large
build. The fork is `github.com/Bindles/xsv`; the branch is
`bindles/xsv-polish`.

The branch starts from upstream commit `f430466`, which adds the unmaintained
notice. The first test run exposed the Windows `rand` crash before any command
fixes could be trusted. After the harness update, the baseline was 426 passing
tests.

Work was constrained to the fork. No upstream branch was modified. Commits use
the `Bindles` identity and contain no AI attribution.

## Documentation, CI and metadata pass

The following smaller fixes were made alongside the command work:

- Corrected misleading help text, command descriptions and comments.
- Fixed the README quick-tour `sample.csv` example so it uses the actual file.
- Removed dead badges from the README.
- Changed the old `git://` install URL to HTTPS.
- Replaced the flake-only Nix command with `nix-env -iA nixpkgs.xsv`.
- Corrected the AppVeyor cache path and its comments.
- Removed the broken `rustc` line from the Makefile debug target.
- Declared `edition = "2015"` explicitly instead of leaving Cargo to default to
  it with a warning.
- Raised `rust-version` to 1.85 after checking the dependency metadata; the
  test dependencies require 1.85. An earlier 1.82 claim was too low.
- Replaced deprecated APIs: `io::Error::other`, `Box<dyn ...>`, `repeat_n`,
  `if let` instead of unit `map`, derived `Default`, `usize::MAX`, and removal
  of the old `AsciiExt` import.
- Added the output-safety helper and tests described above.

These changes do not alter the command set. They remove warnings, stale
instructions and misleading documentation.

## Verification ledger

Run from `work/xsv` on Windows with Rust 1.97.1:

```text
cargo test
    451 passed; 0 failed; 0 ignored

cargo build
    0 warnings

cargo build --release
    exit 0, 0 warnings
```

CLI smoke checks performed with the release binary:

- `headers` on one file and on multiple files;
- `headers --intersect`;
- `join --cross` with different selection widths;
- seeded indexed `sample` twice, comparing output;
- `slice` with a start past the end;
- `select` on empty data and `-` on empty data;
- output guard for `fmt`, `select`, `cat` and `index`;
- hard-link output guard;
- `split` and `partition` generated-name guards;
- normal `split`, `partition`, `fmt -o` and `fmt -o -`.

The public branch was checked at the remote:

```text
branch: bindles/xsv-polish
author: Bindles <bindles2@gmail.com>
```

## Commit ledger

| Commit | Subject |
| --- | --- |
| `dffb2c0` | Update the test harness and dependencies |
| `e0dcb08` | Fix command edge cases and polish help text |
| `0607fd9` | Propagate errors from parallel workers |
| `aa285ac` | Declare the crate edition and minimum Rust version |
| `6353602` | Refuse output paths that overwrite the input |
| `c0145b9` | Prevent overwriting inputs through hard links and generated names |
| `0b9cb80` | Document every command and record the polish work |
| `0bc4f4b` | Remove the last test-build warning |
| `68905ed` | Correct output-format docs and make hard-link test repeatable |
| `fb83149` | Record documentation corrections in the journal |
| `142a7f5` | Add README/help consistency test and correct stats note |
| `fac8607` | Correct empty-value mode documentation and add stats test |

Full history: https://github.com/Bindles/xsv/commits/bindles/xsv-polish

The table lists the substantive code and documentation commits. Later
bookkeeping commits are visible in the full history.

## Remaining work

These items are known and intentionally left for later:

- No regression test forces a parallel worker failure. The success paths are
  tested; the error path is implemented but not deterministically triggered.
- Clippy still reports style-only lints such as needless borrows, static
  lifetimes and redundant field names. There are no deprecation,
  future-incompatibility or non-local-impl warnings from the changed code.
- The crate uses edition 2015. A 2018 migration was attempted with `cargo fix`
  but requires a large manual `crate::` path rewrite, so it was not forced into
  this branch.
- The declared MSRV is 1.85, but the tests were run only with Rust 1.97.1.
- The tests were run on Windows. Linux and macOS were not available for this
  pass.
- Output files are not written transactionally. The safety guard prevents
  input truncation, but a later error can leave partial output.
