mod cli;
mod error;
mod output;
mod search;

use clap::Parser;
use cli::Args;
use error::CustomError;

//åäö
//Box<dyn std::error::Error
fn main() -> Result<(), CustomError> {
    let args: Args = Args::parse();
    search::run_search(&args)
}
