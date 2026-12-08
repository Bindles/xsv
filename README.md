# xsv

`xsv` is a fast, composable command-line toolkit for CSV data. It can index,
slice, count, select, search, sort, join, split, format and summarize CSV
files. Most commands read CSV from standard input and write CSV to standard
output, so they chain naturally with pipes.

This repository is the `Bindles/xsv` fork. Upstream `BurntSushi/xsv` is
unmaintained. This branch keeps the original design and adds tested fixes,
safety checks and complete documentation.

> **Project status:** Upstream `xsv` is unmaintained. The original author
> recommends [qsv](https://github.com/dathere/qsv) and
> [xan](https://github.com/medialab/xan) for active development. This fork
> contains a polished branch with bug fixes; it is not a claim that the
> upstream project is active again.

Dual-licensed under MIT or the [UNLICENSE](https://unlicense.org).

## Contents

- [Why xsv](#why-xsv)
- [Installation](#installation)
- [Quick start](#quick-start)
- [Core concepts](#core-concepts)
  - [Global interface](#global-interface)
  - [CSV data and headers](#csv-data-and-headers)
  - [Input and output](#input-and-output)
  - [Delimiters](#delimiters)
  - [Column selectors](#column-selectors)
  - [Indexes](#indexes)
  - [Parallel jobs](#parallel-jobs)
  - [Errors and exit codes](#errors-and-exit-codes)
- [Commands](#commands)
  - [Command overview](#command-overview)
  - [`cat`](#xsv-cat)
  - [`count`](#xsv-count)
  - [`fixlengths`](#xsv-fixlengths)
  - [`flatten`](#xsv-flatten)
  - [`fmt`](#xsv-fmt)
  - [`frequency`](#xsv-frequency)
  - [`headers`](#xsv-headers)
  - [`help`](#xsv-help)
  - [`index`](#xsv-index)
  - [`input`](#xsv-input)
  - [`join`](#xsv-join)
  - [`partition`](#xsv-partition)
  - [`reverse`](#xsv-reverse)
  - [`sample`](#xsv-sample)
  - [`search`](#xsv-search)
  - [`select`](#xsv-select)
  - [`slice`](#xsv-slice)
  - [`sort`](#xsv-sort)
  - [`split`](#xsv-split)
  - [`stats`](#xsv-stats)
  - [`table`](#xsv-table)
- [Performance and memory](#performance-and-memory)
- [Output safety](#output-safety)
- [Compatibility](#compatibility)
- [Testing](#testing)
- [Development journal](#development-journal)
- [Limitations](#limitations)
- [License](#license)
- [Naming collision](#naming-collision)

## Why xsv

`xsv` is built around three rules:

1. Simple tasks should be easy.
2. Performance trade-offs should be visible in the command-line interface.
3. Composition should not come at the expense of performance.

The result is a small set of commands that work on CSV data without loading
the whole file unless the operation requires it. An optional index gives
constant-time access to record counts and fast random access for sampling,
slicing, splitting and statistics.

Use `xsv` when you want to:

- inspect a CSV file without opening a spreadsheet;
- keep data in a pipe and avoid temporary files;
- work with large files that do not fit comfortably in memory;
- make repeatable, scriptable data transformations;
- get quick summaries before loading data into a database.

## Installation

### Requirements

- Rust 1.85 or newer.
- Cargo, normally installed with Rust.
- Windows, Linux or macOS.

The crate currently uses Rust edition 2015 and declares `rust-version = "1.85"`.
It is tested on Rust 1.97.1 on Windows. Newer stable Rust versions should work.
An older toolchain is not supported.

### Build from this repository

```bash
git clone https://github.com/Bindles/xsv
cd xsv
git switch bindles/xsv-polish
cargo build --release
```

The binary is written to:

```text
./target/release/xsv
```

Run it directly:

```bash
./target/release/xsv --version
```

### Install with Cargo

Install this branch from the fork:

```bash
cargo install --git https://github.com/Bindles/xsv \
  --branch bindles/xsv-polish
```

Cargo installs the binary into `$HOME/.cargo/bin` by default. Add that directory
to your `PATH` if it is not already there. Use `--force` to replace an existing
installation.

### Prebuilt packages and upstream releases

The upstream project publishes binary releases. Those binaries may not include
the fixes in this branch. Build from this repository if you need the current
branch behavior.

Package-manager packages may also track upstream:

```bash
# macOS Homebrew
brew install xsv

# macOS MacPorts
sudo port install xsv

# Nix
nix-env -iA nixpkgs.xsv
```

Check the installed version and behavior before you rely on a package-manager
build.

### Verify the installation

```bash
xsv --version
xsv --list
```

`--list` prints the installed command names. `xsv <command> --help` prints the
full help for one command.

## Quick start

Create a small CSV file:

```bash
cat > cities.csv <<'EOF'
name,city,population
Ada,London,8982000
Grace,New York,8336817
Alan,Cambridge,145700
EOF
```

List the columns:

```bash
$ xsv headers cities.csv
1   name
2   city
3   population
```

Count the data records. The header row is not counted:

```bash
$ xsv count cities.csv
3
```

Create an index. The index is written to `cities.csv.idx`:

```bash
$ xsv index cities.csv
```

The index is used automatically by commands that can benefit from it:

```bash
$ xsv slice --start 1 --len 1 cities.csv
name,city,population
Grace,New York,8336817
```

Select columns and pipe into another command:

```bash
$ xsv select city,population cities.csv | xsv sort -N -s population -R
city,population
London,8982000
New York,8336817
Cambridge,145700
```

Summarize every column:

```bash
$ xsv stats --everything cities.csv
field,type,sum,min,max,min_length,max_length,mean,stddev,median,mode,cardinality
name,Unicode,,Ada,Grace,3,5,,,,N/A,3
city,Unicode,,Cambridge,New York,6,9,,,,N/A,3
population,Integer,17464517,145700,8982000,6,7,5821505.666666666,4022034.5390690295,8336817,N/A,3
```

Show the most common values in one column:

```bash
$ xsv frequency --select city --limit 2 cities.csv
field,value,count
city,Cambridge,1
city,London,1
```

Render a human-readable table:

```bash
$ xsv table cities.csv
name   city       population
Ada    London     8982000
Grace  New York   8336817
Alan   Cambridge  145700
```

## Core concepts

### Global interface

```text
Usage:
    xsv <command> [<args>...]
    xsv [options]

Options:
    --list        List all commands available.
    -h, --help    Display this message.
    <command> -h  Display the command help message.
    --version     Print version info and exit.
```

- `xsv --list` prints the installed commands.
- `xsv --version` prints the version.
- `xsv --help` or `xsv help` prints the main help.
- `xsv <command> --help` prints the help for one command. `-h` is the short
  form.
- Running `xsv` with no command prints the command list and exits with status
  0.
- Command names are lowercase. `xsv SELECT` is rejected with a suggestion.

### CSV data and headers

`xsv` treats CSV as a sequence of records. Each record contains fields. By
default, every command that accepts a header row treats the first row as field
names. The rest of the records are data.

- Field values are bytes, not required to be UTF-8.
- Quoted fields, embedded commas, embedded newlines and doubled quotes follow
  the standard CSV rules understood by the Rust `csv` crate.
- Records do not have to have the same number of fields for every command.
  Commands that need a rectangular shape report an error or provide an explicit
  way to pad or truncate.
- A missing header row is common for machine-generated data. Use `--no-headers`
  (`-n`) where the command supports it.

Header names are used by selectors, joins, partitioning and statistics. When
`--no-headers` is set, columns are referred to by their 1-based index instead.

### Input and output

Most commands use this shape:

```text
xsv <command> [options] [<input>]
```

Input rules:

- `<input>` is a file path.
- `-` means standard input.
- If `<input>` is omitted, the command reads standard input, unless the command
  requires a real file.
- Multi-input commands accept one or more paths. At most one input may be
  standard input.
- `index`, `join` and `partition` have special file requirements. See their
  command sections.

Output rules:

- By default, CSV output goes to standard output.
- `--output <file>` (`-o <file>`) writes to a file.
- `-o -` writes to standard output explicitly.
- `headers`, `count`, `flatten`, `split` and `partition` do not have `-o`.
  `headers`, `count` and `flatten` write to standard output. `split` and
  `partition` create files in a directory.
- Output CSV uses the comma as the field delimiter unless a command says
  otherwise, and uses `\n` as the record terminator unless `fmt --crlf` is used.

See [Output safety](#output-safety) for the rule that prevents a command from
overwriting its own input.

### Delimiters

Use `--delimiter <arg>` (`-d <arg>`) to read a file that uses a different field
delimiter. The value must be one ASCII character. The two-character string
`\t` is also accepted for a tab.

```bash
xsv headers --delimiter '\t' data.tsv
xsv count --delimiter ';' data.csv
```

`fmt` and `input` can change the written delimiter. `fmt --out-delimiter <arg>`
sets the output field delimiter. The default is a comma. `fmt --ascii` writes
the ASCII unit separator (`0x1F`) between fields and the ASCII record
separator (`0x1E`) between records.

### Column selectors

Commands that take a column selection use this syntax. Columns are numbered
from 1.

```bash
# First column by index
xsv select 1 data.csv

# Columns 1 through 4 by index
xsv select 1-4 data.csv

# Columns by header name
xsv select Country,City data.csv

# A range by header name
xsv select Header1-Header4 data.csv

# From the third column to the last
xsv select 3- data.csv

# Remove the first two columns
xsv select '!1-2' data.csv

# The third column named Foo. The bracket index starts at 0.
xsv select 'Foo[2]' data.csv

# Reorder and duplicate columns
xsv select '3-1,Header3-Header1,Header1,Foo[2],Header1' data.csv

# Quote names that contain selector syntax
xsv select '"Date - Opening","Date - Actual Closing"' data.csv
```

Rules:

- Indices start at 1.
- A header name may be used instead of an index when headers are present.
- A range uses two indices or two header names. A reversed range reverses the
  output order.
- A selection that begins with `!` removes the selected columns. Put the whole
  selection in quotes so the shell does not interpret `!`.
- `Name[N]` selects the N-th occurrence of a duplicate header name. N starts
  at 0. Without a bracket, the first occurrence is used.
- Quoted names allow commas, spaces, brackets and dashes in header names.
- Header names are matched exactly.
- With `--no-headers`, use indices only.

The same syntax is accepted by `select`, `sort`, `search`, `frequency`,
`stats`, `partition` and the two column selectors of `join`. `partition` and
`join` have special rules about how many columns a selection may contain.

### Indexes

An index is a sidecar file that stores the byte offset of each CSV record. It
lets commands jump to a record without scanning the preceding records.

Create an index:

```bash
xsv index data.csv
```

This writes `data.csv.idx`. The index is then used automatically by commands
that can take advantage of it:

- `count`: returns a count without scanning the data.
- `slice`: parses only the records in the slice.
- `sample`: can use random access when the sample is small.
- `stats`: can process indexed chunks in parallel.
- `frequency`: can process indexed chunks in parallel.
- `split`: can process indexed chunks in parallel.

Rules and cautions:

- `index` does not read from standard input. Give it a file path.
- Regenerate the index after the CSV file changes. A stale index can produce
  errors or incorrect offsets.
- The default index name is `<input>.idx`. Commands look for that name only.
  An index written with `index --output other.idx` is not found automatically.
- Creating an index reads the whole CSV file once. It is fast compared with
  most analysis commands, but it is not free.
- An index is not a database. It does not store the data, only record offsets.

### Parallel jobs

Some commands accept `--jobs <n>` (`-j <n>`):

- `split`
- `stats`
- `frequency`

The value is the number of worker threads. `0`, the default, means one thread
per available CPU.

Parallel execution is most effective when an index exists, because each worker
can seek to its own chunk. Without an index, the command uses its sequential
path, or the workers share the input stream. A worker opens its own file handle.
If a worker fails, the command returns an error after the workers are drained;
it does not silently skip a chunk.

Use `-j 1` to force serial execution. This is useful for debugging or for
systems where opening several file handles is expensive.

### Errors and exit codes

- Success exits with status `0`.
- A broken pipe is treated as success, which makes `xsv ... | head` behave
  normally.
- Usage errors, CSV errors, I/O errors and other failures exit with a non-zero
  status, normally `1`.
- Error messages go to standard error.
- Some commands stream their output. If an error occurs in the middle of a
  stream, part of the output may already have been written.

Invalid regular expressions, invalid column selections, conflicting range
options and attempts to overwrite an input file are reported as errors rather
than panics.

## Commands

### Command overview

| Command | Purpose | Typical memory and index use |
| --- | --- | --- |
| `cat` | Concatenate rows or columns | Streams; no index |
| `count` | Count data records | Streams; index gives O(1) count |
| `fixlengths` | Pad or truncate records to one length | Two passes without `--length` |
| `flatten` | Show one field per line | Streams; no index |
| `fmt` | Change output delimiter, quoting or line endings | Streams; no index |
| `frequency` | Frequency table for each column | Memory proportional to cardinality |
| `headers` | Show header names or their intersection | Reads headers only |
| `help` | Show the main help and command list | None |
| `index` | Create a record index | Reads the whole input once |
| `input` | Read CSV with custom quoting rules | Streams; no index |
| `join` | Inner, outer or cross join | Hash index of the second input |
| `partition` | Write one file per key value | Keeps one writer per key |
| `reverse` | Reverse record order | Stores all records |
| `sample` | Uniform random sample | Memory proportional to sample |
| `search` | Regex filter on fields | Streams; no index |
| `select` | Select, reorder or drop columns | Streams; no index |
| `slice` | Take a record range | Index gives random access |
| `sort` | Sort records | Stores all records |
| `split` | Split into chunks | Streaming or indexed parallel |
| `stats` | Per-column summary statistics | Streaming by default; extras use memory |
| `table` | Aligned text table | Buffers output for alignment |

### `xsv cat`

Concatenate CSV data by row or by column.

```text
Usage:
    xsv cat rows    [options] [<input>...]
    xsv cat columns [options] [<input>...]
```

Options:

| Option | Meaning |
| --- | --- |
| `-p, --pad` | When concatenating columns, keep every row and pad shorter inputs with empty fields. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data. For `columns`, this has no effect because every input is already treated as headerless data. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

`cat rows` appends all data rows from all inputs. Only the first input's header
row is written. Header rows in later inputs are skipped. All inputs must have
the same number of fields.

`cat columns` joins inputs side by side. It writes one row per position until
the shortest input is exhausted. With `--pad`, it writes until the longest
input is exhausted and fills missing fields with empty values. The first rows
of the inputs are treated as data, so this mode ignores `--no-headers`.

Examples:

```bash
xsv cat rows january.csv february.csv > first-quarter.csv
xsv cat columns names.csv scores.csv --pad > combined.csv
```

### `xsv count`

Count data records.

```text
Usage:
    xsv count [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-n, --no-headers` | Count the first row as a data record. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The header row is excluded unless `--no-headers` is given. If an index exists,
the count is read from the index and the CSV records are not scanned. There is
no `-o` option; the count is written to standard output.

Example:

```bash
$ xsv count --no-headers data.csv
1001
```

### `xsv fixlengths`

Force every record to the same number of fields by padding or truncating.

```text
Usage:
    xsv fixlengths [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-l, --length <arg>` | Force this field count. Must be greater than 0. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

Without `--length`, the target length is the longest record, ignoring trailing
empty fields but using at least 1. This requires two complete passes and
therefore requires a real input file, not standard input. With `--length`, the
command makes one pass, can read standard input, pads short records with empty
fields and truncates long records.

All rows are treated as data; there is no header flag, so a header row is
padded or truncated like any other row.

Examples:

```bash
xsv fixlengths ragged.csv > fixed.csv
xsv fixlengths --length 4 ragged.csv > fixed.csv
```

### `xsv flatten`

Print records in a vertical, labeled view.

```text
Usage:
    xsv flatten [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-c, --condense <arg>` | Limit each field to this length. UTF-8 fields count characters; other fields count bytes. Long values get `...`. |
| `-s, --separator <arg>` | Write this string on its own line between records. Default: `#`. An empty string disables separators. |
| `-n, --no-headers` | Use 1-based field indices instead of header names. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

Each record is printed as one field per line. Labels and values are aligned
with elastic tabstops, so the value column lines up. The separating whitespace
is for display; `flatten` does not produce a tab-separated data format. It
writes to standard output only and has no `-o` option.

Typical use is to view one record at a time:

```bash
xsv slice --index 5 data.csv | xsv flatten
xsv slice --index 5 data.csv | xsv flatten --condense 40
```

### `xsv fmt`

Reformat CSV with a different output delimiter, line ending or quoting style.

```text
Usage:
    xsv fmt [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-t, --out-delimiter <arg>` | Output field delimiter. Default: comma. |
| `--crlf` | Write `\r\n` record terminators. |
| `--ascii` | Use ASCII unit separator (`0x1F`) between fields and ASCII record separator (`0x1E`) between records. |
| `--quote <arg>` | Quote character. Default: `"`. Must be one ASCII character. |
| `--quote-always` | Quote every field, not only fields that need quoting. |
| `--escape <arg>` | Escape character. When set, quotes are escaped with this character and quote doubling is disabled. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

`fmt` treats every row as data. It is useful for converting between comma,
tab and ASCII-delimited files, for forcing CRLF line endings, and for preparing
data for tools with unusual quoting rules.

Examples:

```bash
xsv fmt --out-delimiter '\t' data.csv > data.tsv
xsv fmt --crlf data.csv > windows.csv
xsv fmt --quote-always data.csv > always-quoted.csv
xsv fmt --ascii data.csv > data.ascii
```

### `xsv frequency`

Build a frequency table for each selected column.

```text
Usage:
    xsv frequency [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-s, --select <arg>` | Compute frequencies only for the selected columns. |
| `-l, --limit <arg>` | Keep the N most common values. Default: 10. Use 0 for no limit. |
| `-a, --asc` | Sort by count in ascending order. Default: descending. |
| `--no-nulls` | Do not include empty values in the table. |
| `-j, --jobs <arg>` | Number of parallel workers. 0 means one per CPU. Effective with an index. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Do not treat the first row as headers. The `field` column then contains 1-based indices. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The output is CSV with exactly these columns:

```text
field,value,count
```

Values are trimmed of leading and trailing whitespace. Empty values are shown
as `(NULL)` and are included unless `--no-nulls` is given. Counts are exact, so
memory grows with the number of distinct values in each selected column.

An index enables parallel chunk processing. `--select` avoids the need to pipe
`xsv select` into `frequency`, which would hide the index from the command.

Example:

```bash
$ xsv frequency --select city --limit 3 data.csv
field,value,count
city,London,120
city,Paris,98
city,Berlin,75
```

### `xsv headers`

Print header names, or the intersection of headers from several files.

```text
Usage:
    xsv headers [options] [<input>...]
```

Options:

| Option | Meaning |
| --- | --- |
| `-j, --just-names` | Print names only, without the column index. |
| `--intersect` | Print the intersection of all input headers, without duplicates, in first-file order. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

With one input, the default output has a 1-based index in an aligned first
column, followed by the name. The spacing is display alignment, not a
tab-separated data format. With more than one input, names only are printed
automatically. Without `--intersect`, multiple inputs are concatenated;
duplicates are preserved.
With `--intersect`, only names present in every input are printed, once each.

`headers` reads only the first row of each input. It writes to standard output
and has no `-o` option.

Examples:

```bash
xsv headers data.csv
xsv headers --just-names data.csv
xsv headers --intersect one.csv two.csv
```

### `xsv help`

Print the main help and the command list.

```text
Usage:
    xsv help
```

`xsv help` is equivalent to `xsv --help` and `xsv -h` at the top level. It
writes the top-level usage, options and command list to standard output and
exits with status 0. It does not take a command name; use
`xsv <command> --help` for command-specific help.

### `xsv index`

Create a record index for a CSV file.

```text
Usage:
    xsv index [options] <input>
```

Options:

| Option | Meaning |
| --- | --- |
| `-o, --output <file>` | Write the index to this file instead of `<input>.idx`. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The input must be a real file. The default index path is the input path plus
`.idx`. The index stores record offsets and is used automatically only when it
has the default name. An index written to a custom path must be renamed to
`<input>.idx` before commands can find it.

The index is invalid after the CSV file changes. Recreate it. The index file is
flushed before the command returns; a failed write is reported as an error.

Example:

```bash
xsv index data.csv
xsv count data.csv        # uses data.csv.idx
xsv slice --start 1000 --len 10 data.csv
```

### `xsv input`

Read CSV with custom quoting and escaping rules.

```text
Usage:
    xsv input [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `--quote <arg>` | Quote character. Default: `"`. |
| `--escape <arg>` | Escape character. When set, quotes are escaped with this character and quote doubling is disabled. |
| `--no-quoting` | Disable quote handling completely. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

`input` treats every row as data. It reads unusual CSV and writes normal CSV
with standard quoting, so the result can be processed by other commands.

Examples:

```bash
xsv input --quote "'" --delimiter ';' legacy.csv > normalized.csv
xsv input --no-quoting raw.txt > normalized.csv
```

### `xsv join`

Join two CSV files on selected columns.

```text
Usage:
    xsv join [options] <columns1> <input1> <columns2> <input2>
```

Options:

| Option | Meaning |
| --- | --- |
| `--no-case` | Compare keys case-insensitively. |
| `--left` | Left outer join: keep all rows from the first input. |
| `--right` | Right outer join: keep all rows from the second input. |
| `--full` | Full outer join: keep rows from both inputs. |
| `--cross` | Cartesian product. Use with care: output size is N × M. |
| `--nulls` | Match empty keys. By default, rows with an empty key are ignored. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

Both inputs must be files. Standard input is not supported for `join`.

The default operation is an inner join. Keys are compared after trimming
leading and trailing whitespace. By default the comparison is case-sensitive;
`--no-case` makes it case-insensitive. Empty keys are ignored unless `--nulls`
is given.

The two key selections must have the same number of columns, except with
`--cross`, which ignores key matching and allows different widths. Duplicate
keys produce every matching pair.

Output contains the columns of the first input followed by the columns of the
second input. Headers from both inputs are written unless `--no-headers` is
set. Outer joins pad the missing side with empty fields. Cross joins ignore the
key values but still require the two column arguments; an empty selector `""`
may be used when no key is needed.

Examples:

```bash
xsv join id users.csv user_id orders.csv
xsv join --left id users.csv user_id orders.csv
xsv join --no-case email users.csv email customers.csv
xsv join --cross "" a.csv 1 b.csv
```

### `xsv partition`

Write a separate CSV file for each value of one column.

```text
Usage:
    xsv partition [options] <column> <outdir> [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `--filename <template>` | Filename template. It must contain one `{}`. Default: `{}.csv`. |
| `-p, --prefix-length <n>` | Use only the first n bytes of the key when building the filename. |
| `--drop` | Remove the partition column from the output files. |
| `-n, --no-headers` | Treat the first row as data. By default the header row is written to every output file. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The column selection must resolve to exactly one column. The output directory
is created if needed.

Keys are sanitized for filenames: non-word characters are removed. An empty
result becomes `empty`. If two keys produce the same filename, later files get
a numeric suffix such as `_1`, `_2`. The input's full key value is still written
to the data unless `--drop` removes the column; `--prefix-length` affects only
the filename.

Generated output names are checked against the input. If a partition file
would overwrite the input, the command fails before opening it.

Examples:

```bash
xsv partition country parts/ data.csv
xsv partition country parts/ --filename 'country-{}.csv' data.csv
xsv partition country parts/ --drop --prefix-length 2 data.csv
```

### `xsv reverse`

Reverse the order of records.

```text
Usage:
    xsv reverse [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Reverse the header row with the data. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The header stays in place by default. All data records are stored in memory, so
this is not suitable for files that are much larger than available memory.

Example:

```bash
xsv reverse --no-headers log.csv
```

### `xsv sample`

Draw a uniform random sample of records.

```text
Usage:
    xsv sample [options] <sample-size> [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `--seed <number>` | Random seed. The same seed and data produce the same sample. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as part of the population. By default the header is always written. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The sample size is required. If it is larger than the number of records, all
records are returned.

Without an index, the command uses reservoir sampling: it visits every record
once and keeps memory proportional to the sample size. With an index, it uses
random access when the sample is at most 10% of the record count; this parses
only the selected records. The output order is not guaranteed; use `sort` after
sampling if you need a stable order.

`--seed` makes both the indexed and non-indexed paths reproducible. Without it,
a fresh random seed is used.

Examples:

```bash
xsv sample 100 data.csv
xsv sample --seed 42 100 data.csv
xsv sample 10 --output sample.csv data.csv
```

### `xsv search`

Keep rows where a regular expression matches at least one searched field.

```text
Usage:
    xsv search [options] <regex> [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-i, --ignore-case` | Case-insensitive matching. |
| `-s, --select <arg>` | Search only the selected columns. The full row is still written on a match. |
| `-v, --invert-match` | Keep rows that do not match. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The regular expression uses Rust `regex` syntax. Look-around and backreferences
are not supported. An invalid expression is reported as an error before the
input is processed. The header row is written unless `--no-headers` is set.

Examples:

```bash
xsv search '^New' --select city data.csv
xsv search --ignore-case 'error|warning' --select message log.csv
xsv search --invert-match '^#' data.csv
```

### `xsv select`

Select, reorder, duplicate or remove columns.

```text
Usage:
    xsv select [options] [--] <selection> [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data and use 1-based indices in the selection. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

See [Column selectors](#column-selectors) for the full selector syntax. The
output contains the selected columns in the requested order. Duplicate columns
are allowed. Header names are rewritten to the selected names unless
`--no-headers` is set.

Use `--` before a selection that starts with a dash or another character that
the argument parser could confuse with an option.

Empty input without headers cannot resolve a named selection and is reported as
an error. A doubled quote in a quoted header name is handled as an escaped
quote.

Examples:

```bash
xsv select 1,4 data.csv
xsv select 'Country,City,Population' data.csv
xsv select '!1-2' data.csv
xsv select '3-1' data.csv
```

### `xsv slice`

Take a range of data records.

```text
Usage:
    xsv slice [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-s, --start <n>` | First record to include. 0-based. |
| `-e, --end <n>` | Record to stop before. Half-open. |
| `-l, --len <n>` | Number of records to include. Use instead of `--end`. |
| `-i, --index <n>` | Select exactly one record. Shortcut for `--start n --len 1`. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The range does not include the header. Start defaults to 0. End defaults to the
end of the file. `--index` cannot be combined with `--start`, `--end` or
`--len`. `--end` and `--len` cannot be used together. `--end` must be greater
than or equal to `--start`. A length that overflows the range is reported as an
error.

A start at or past the last record produces a valid empty result. The header is
still written when headers are enabled. With an index, only the sliced records
are parsed. Without an index, records before the start are read and discarded.

Examples:

```bash
xsv slice --start 10 --len 5 data.csv
xsv slice --index 0 data.csv
xsv slice --start 1000 data.csv
```

### `xsv sort`

Sort records lexicographically or numerically.

```text
Usage:
    xsv sort [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-s, --select <arg>` | Sort by the selected columns. |
| `-N, --numeric` | Compare values as numbers. |
| `-R, --reverse` | Reverse the order. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data and include it in the sort. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The default comparison is bytewise lexicographic order over the selected
fields. With `--numeric`, each field is parsed as an integer or a floating-point
number. Non-numeric fields sort before numeric fields. NaN values sort after
numbers in ascending order and before numbers in reverse order. Equal keys keep
their original relative order where the standard library sort is stable.

All records are stored in memory. The header stays in place unless
`--no-headers` is set.

Examples:

```bash
xsv sort --select population --numeric --reverse data.csv
xsv sort --select last_name,first_name data.csv
```

### `xsv split`

Split one CSV file into chunk files.

```text
Usage:
    xsv split [options] <outdir> [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-s, --size <n>` | Records per chunk. Default: 500. Must be greater than 0. |
| `-j, --jobs <n>` | Worker threads. 0 means one per CPU. Effective with an index. |
| `--filename <template>` | Filename template with one `{}`. Default: `{}.csv`. The placeholder is the 0-based index of the first record in the chunk. |
| `-n, --no-headers` | Treat the first row as data, not as a header. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The output directory is created if needed. Each chunk is a complete CSV file.
With headers, every chunk starts with the header row. The output filenames are
based on the start offset, so a 500-row chunk starting at record 1000 is named
`1000.csv` by default.

With an index, chunks are processed in parallel. Worker errors are returned;
the command does not report success when a chunk failed. Generated filenames
are checked against the input file. If a chunk name would overwrite the input,
the command fails before opening that chunk.

Examples:

```bash
xsv split chunks/ data.csv
xsv split --size 1000 --filename 'part-{}.csv' chunks/ data.csv
xsv split --jobs 4 chunks/ data.csv
```

### `xsv stats`

Compute per-column statistics.

```text
Usage:
    xsv stats [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-s, --select <arg>` | Compute statistics only for the selected columns. |
| `--everything` | Enable median, mode and cardinality. |
| `--mode` | Add the most frequent value. |
| `--cardinality` | Add the number of distinct values, including empty values. |
| `--median` | Add the numeric median. |
| `--nulls` | Include empty values in the population for mean and standard deviation. |
| `-j, --jobs <arg>` | Worker threads. 0 means one per CPU. Effective with an index. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-n, --no-headers` | Treat the first row as data and include it in the statistics. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

The output is CSV. The default columns are:

```text
field,type,sum,min,max,min_length,max_length,mean,stddev
```

`--median` adds `median`. `--mode` adds `mode`. `--cardinality` adds
`cardinality`. `--everything` adds all three in the order `median,mode,cardinality`.

Column types:

- `Integer`: every non-empty value parses as an `i64`.
- `Float`: values parse as numbers and at least one needs a float.
- `Unicode`: values are valid UTF-8 and are not all numbers.
- `NULL`: every value is empty.
- `Unknown`: a value is not valid UTF-8.

Type merging is conservative: integers become floats when needed, and numeric
columns become Unicode if any value is non-numeric. Empty values do not change
the type.

Statistics:

- `sum` is numeric only.
- `min` and `max` are numeric for numeric columns and lexicographic for
  Unicode columns.
- `min_length` and `max_length` are byte lengths.
- `mean` and `stddev` are numeric only. Empty values are excluded unless
  `--nulls` is given.
- `median` is numeric only.
- `mode` is the most frequent value chosen by the stats engine. It prints
  `N/A` when it cannot choose a unique value, and a blank field when every
  value is empty.
- `cardinality` is the number of distinct values, including empty values.
- `--nulls` affects mean and standard deviation only.

The default statistics stream and use constant memory. `--mode`,
`--cardinality` and `--median` store additional per-column data. With an index,
`--jobs` greater than 1 processes chunks in parallel; worker failures are
reported. `--select` is preferred over piping from `select`, because a pipe
hides the index.

Example:

```bash
$ xsv stats --everything cities.csv
field,type,sum,min,max,min_length,max_length,mean,stddev,median,mode,cardinality
name,Unicode,,Ada,Grace,3,5,,,,N/A,3
city,Unicode,,Cambridge,New York,6,9,,,,N/A,3
population,Integer,17464517,145700,8982000,6,7,5821505.666666666,4022034.5390690295,8336817,N/A,3
```

### `xsv table`

Render CSV as an aligned text table.

```text
Usage:
    xsv table [options] [<input>]
```

Options:

| Option | Meaning |
| --- | --- |
| `-w, --width <n>` | Minimum column width. Default: 2. |
| `-p, --pad <n>` | Minimum spaces between columns. Default: 2. |
| `-c, --condense <n>` | Limit field length. UTF-8 fields count characters; other fields count bytes. Long values get `...`. |
| `-o, --output <file>` | Write to a file instead of standard output. |
| `-d, --delimiter <arg>` | Input field delimiter. Default: comma. |
| `-h, --help` | Show help. |

`table` treats the first row as data. It uses elastic tabstops, so columns stay
aligned even with Unicode characters. Output is space-aligned text, not quoted
CSV and not a tab-separated data format. The command buffers the table in memory
to align columns; trim large input with `sample` or `slice` before using it.

Example:

```bash
xsv table data.csv
xsv table --condense 40 data.csv
xsv sample 20 data.csv | xsv table
```

## Performance and memory

| Command | Memory | Index benefit | Parallel |
| --- | --- | --- | --- |
| `cat rows` | Streaming | No | No |
| `cat columns` | One row per input | No | No |
| `count` | Streaming | O(1) count | No |
| `fixlengths` | Streaming after a size pass | No | No |
| `flatten` | Streaming | No | No |
| `fmt` | Streaming | No | No |
| `frequency` | Cardinality per selected column | Chunked parallel tables | Yes, with index |
| `headers` | Header row per input | No | No |
| `index` | Index output | Creates it | No |
| `input` | Streaming | No | No |
| `join` | Hash index of second input | No | No |
| `partition` | One writer per key | No | No |
| `reverse` | All records | No | No |
| `sample` | Proportional to sample | Random access at or below 10% | No |
| `search` | Streaming | No | No |
| `select` | Streaming | No | No |
| `slice` | Slice size | Random access | No |
| `sort` | All records | No | No |
| `split` | One chunk per worker | Chunk seeking | Yes, with index |
| `stats` | Streaming by default | Chunked parallel stats | Yes, with index |
| `table` | Buffer for alignment | No | No |

The index is the main performance tool. Create it once for repeated analysis,
then regenerate it when the data changes. Use `-j 1` when parallel file handles
or memory use are a problem. Use `--select` instead of a pipe when a command
supports it, so the index remains visible.

## Output safety

Commands that write CSV with `--output` check the output path against the input
before they open the writer. The same check applies to generated filenames in
`split` and `partition`.

The check uses file identity, not only the spelling of the path. It catches:

- identical path strings;
- relative and absolute forms of the same path;
- path aliases such as `./data.csv` and `data.csv`;
- symbolic links to the input;
- hard links to the input.

If the output would overwrite the input, the command fails with:

```text
input and output are the same file: <path>
```

This happens before the input is truncated. Normal output to a different file
and `-o -` to standard output continue to work.

`split` and `partition` create filenames from record values or chunk offsets.
Those names are checked before each file is opened. For example, splitting
`0.csv` into the current directory with the default template would create
`0.csv`; the command refuses instead of replacing the input. The same applies
when a partition key sanitizes to the input filename.

This guard does not make output atomic. A later I/O or CSV error can still leave
a partially written output file. Use a temporary file and rename it if you need
all-or-nothing output.

## Compatibility

- Rust 1.85 or newer is required.
- The crate uses edition 2015.
- Data fields are bytes; input does not have to be UTF-8.
- Regular expressions use Rust `regex`.
- The code is tested on Windows with Rust 1.97.1. Linux and macOS use the same
  Rust APIs and should work, but this branch has not been tested there.
- The declared MSRV covers the current dependencies, including the test
  dependency `quickcheck`, which requires Rust 1.85.
- The binary handles broken pipes as a normal early exit.

## Testing

Run the integration test suite:

```bash
cargo test
```

At the time of this documentation pass, the suite reports:

```text
test result: ok. 450 passed; 0 failed; 0 ignored
```

The suite includes a documentation consistency check. It compares the option
flags in each command's README table with the flags in that command's `--help`
output, so a missing or renamed option fails the test.

Run a release build:

```bash
cargo build --release
```

Check compiler warnings:

```bash
cargo build
```

The normal build and the test build complete without warnings. Clippy reports
style-only lints; no deprecation, future-incompatibility or non-local-impl
warnings remain from the changed code.

## Development journal

See [BLOG.md](BLOG.md) for a dated, narrative record of the work on this branch:
the defects found, the fixes made, the tests added and the checks run. The
journal is the project history; this README is the user reference.

## Limitations

- Upstream `xsv` is unmaintained. Security and compatibility fixes depend on
  this fork.
- `join`, `sort`, `reverse` and `table` have memory costs described above.
- `frequency` memory grows with the number of distinct values.
- `join` requires two file paths; it does not read standard input.
- `index` requires a file path; it does not index standard input.
- The crate is still on edition 2015.
- The index format is tied to the CSV byte layout. Edit the CSV and the index
  becomes invalid.
- The output-safety guard prevents overwriting inputs, but it is not a
  transactional file writer.
- Platform coverage is Windows-first for this branch. Linux and macOS are not
  tested here.

## License

This project is dual-licensed under the MIT license and the UNLICENSE. See
[LICENSE-MIT](LICENSE-MIT) and [UNLICENSE](UNLICENSE).

## Naming collision

This project is unrelated to another project with the same name:
https://mj.ucw.cz/sw/xsv/

## Acknowledgements

The original `xsv` was created by Andrew Gallant. This fork keeps the original
license, command design and data model, and adds the fixes and documentation
recorded in [BLOG.md](BLOG.md).
