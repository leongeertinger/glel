use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
pub struct Args {
    pub pattern: String,
    pub path: PathBuf,

}

