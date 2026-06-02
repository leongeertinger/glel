use crate::cli::Args;
use crate::error::CustomError;
use crate::output;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn run_search(args: &Args) -> Result<(), CustomError> {
    let content: File = File::open(&args.path)
        .map_err(|err| CustomError(format!("Error opening {:?}: {}", &args.path, err)))?;

    let reader: BufReader<File> = BufReader::new(content);
    find_matches(reader, args)?;
    Ok(())
}

fn find_matches(reader: BufReader<File>, args: &Args) -> Result<(), CustomError> {
    for (row_num, line) in reader.lines().enumerate() {
        let line: String =
            line.map_err(|err| CustomError(format!("Error reading {:?}: {}", &args.path, err)))?;

        if line.contains(&args.pattern) {
            output::output_highlighted_word(&args.pattern, &line, row_num + 1)?;
        }
    }
    Ok(())
}
