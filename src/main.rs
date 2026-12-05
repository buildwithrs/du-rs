use std::io;

use clap::Parser;
use du_rs::{Args, dir_size};

fn main() -> io::Result<()> {
    println!("Disk Usage build with Rust");

    let opts = Args::parse();
    // println!("opts: {:?}", opts);

    calculate_disk(&opts)
}

fn calculate_disk(opts: &Args) -> io::Result<()> {
    let (total, files) = dir_size(&opts.dir)?;

    println!("{}\t{}", human_size(total, opts), opts.dir.display());
    if opts.summary {
        return Ok(());
    }

    for f in files {
        if opts.depth.is_some() {
            if !f.is_dir || f.level > opts.depth.unwrap() {
                continue;
            }

            println!("{}\t{}", human_size(f.size, opts), f.name.display());
            continue;
        }

        if !opts.show_files && !f.is_dir {
            continue;
        }

        println!("{}\t{}", human_size(f.size, opts), f.name.display());
    }

    Ok(())
}

fn human_size(bs_sz: u64, opts: &Args) -> String {
    if opts.in_kilo {
        return format!("{}KB", bs_sz / 1024);
    }

    if opts.in_mega {
        return format!("{}MB", bs_sz / (1024 * 1024));
    }

    // return number of blocks
    if !opts.human {
        return format!("{}", bs_sz / 512);
    }

    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut idx = 0;
    let mut total = bs_sz;
    while total >= 1024 && idx < units.len() - 1 {
        total /= 1024;
        idx += 1;
    }

    format!("{:.2}{}", total, units[idx])
}
