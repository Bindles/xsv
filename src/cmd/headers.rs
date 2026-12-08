use std::collections::HashSet;
use std::io;

use tabwriter::TabWriter;

use CliResult;
use config::Delimiter;
use util;

static USAGE: &'static str = "
Prints the fields of the first row in the CSV data.

These names can be used in commands like 'select' to refer to columns in the
CSV data.

Note that multiple CSV files may be given to this command. This is useful with
the --intersect flag.

Usage:
    xsv headers [options] [<input>...]

headers options:
    -j, --just-names       Only show the header names (hide column index).
                           This is automatically enabled if more than one
                           input is given.
    --intersect            Shows the intersection of all headers in all of
                           the inputs given.

Common options:
    -h, --help             Display this message
    -d, --delimiter <arg>  The field delimiter for reading CSV data.
                           Must be a single character. (default: ,)
";

#[derive(Deserialize)]
struct Args {
    arg_input: Vec<String>,
    flag_just_names: bool,
    flag_intersect: bool,
    flag_delimiter: Option<Delimiter>,
}

pub fn run(argv: &[&str]) -> CliResult<()> {
    let args: Args = util::get_args(USAGE, argv)?;
    let configs = util::many_configs(
        &*args.arg_input, args.flag_delimiter, true)?;

    let num_inputs = configs.len();
    let mut headers: Vec<Vec<u8>> = vec![];
    let mut intersect: Option<HashSet<Vec<u8>>> = None;
    for (i, conf) in configs.into_iter().enumerate() {
        let mut rdr = conf.reader()?;
        let file_headers: Vec<Vec<u8>> =
            rdr.byte_headers()?.iter().map(|h| h.to_vec()).collect();
        if i == 0 {
            headers = file_headers;
            if args.flag_intersect {
                intersect = Some(headers.iter().cloned().collect());
            }
        } else if let Some(ref mut keep) = intersect {
            keep.retain(|h| file_headers.iter().any(|fh| fh == h));
        } else {
            headers.extend(file_headers);
        }
    }
    if let Some(keep) = intersect {
        let mut seen = HashSet::new();
        headers.retain(|h| keep.contains(h) && seen.insert(h.clone()));
    }

    let mut wtr: Box<dyn io::Write> =
        if args.flag_just_names {
            Box::new(io::stdout())
        } else {
            Box::new(TabWriter::new(io::stdout()))
        };
    for (i, header) in headers.into_iter().enumerate() {
        if num_inputs == 1 && !args.flag_just_names {
            write!(&mut wtr, "{}\t", i+1)?;
        }
        wtr.write_all(&header)?;
        wtr.write_all(b"\n")?;
    }
    wtr.flush()?;
    Ok(())
}
