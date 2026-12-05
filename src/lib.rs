use std::path::PathBuf;

use clap::Parser;

pub mod disk;

pub use disk::dir_size;

#[derive(Debug, Parser)]
#[command(name = "du-rs", version = "0.0.1", disable_help_flag = true)]
pub struct Args {
    #[arg(short = 'h')]
    pub human: bool,

    #[arg(short = 's')]
    pub summary: bool,

    #[arg(short = 'a')]
    pub show_files: bool,

    #[arg(short = 'd')]
    pub depth: Option<u32>,

    #[arg(short = 'k')]
    pub in_kilo: bool,

    #[arg(short = 'm')]
    pub in_mega: bool,

    pub dir: PathBuf,
}
