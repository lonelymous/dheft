use clap::Parser;
use rayon::prelude::*;
use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use walkdir::WalkDir;

/// Fast, parallel directory size summarizer with live output
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to directory to scan
    path: PathBuf,

    /// Number of threads to use (defaults to number of logical CPUs)
    #[arg(short, long)]
    threads: Option<usize>,

    /// Follow symbolic links (may double-count or loop)
    #[arg(short, long, default_value_t = false)]
    follow: bool,

    /// Sort the output at the end by size descending
    #[arg(long, default_value_t = false)]
    sort: bool,
}

fn humanize(bytes: u128) -> String {
    if bytes < 1024 {
        return format!("{} B", bytes);
    }
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut i = 0;
    let mut value = bytes as f64;
    while value >= 1024.0 && i < units.len() - 1 {
        value /= 1024.0;
        i += 1;
    }
    format!("{:.2} {}", value, units[i])
}

fn dir_size(path: &Path, follow: bool) -> u128 {
    let mut total: u128 = 0;
    let walker = WalkDir::new(path).follow_links(follow);
    for entry in walker.into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() {
            if let Ok(md) = entry.metadata() {
                total += md.len() as u128;
            }
        }
    }
    total
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    if let Some(t) = args.threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(t)
            .build_global()
            .expect("Failed to build thread pool");
    }

    let start = Instant::now();
    let root = args.path;

    if !root.exists() || !root.is_dir() {
        eprintln!("Path must be an existing directory");
        std::process::exit(1);
    }

    let children: Vec<DirEntry> = fs::read_dir(&root)?
        .filter_map(Result::ok)
        .collect();

    let total_size = Mutex::new(0u128);
    let output_lock = Mutex::new(());
    let results = Arc::new(Mutex::new(Vec::new()));

    children.par_iter().for_each(|d| {
        let path = d.path();
        let size = match d.metadata() {
            Ok(md) => {
                if md.is_file() {
                    md.len() as u128
                } else if md.is_dir() {
                    dir_size(&path, args.follow)
                } else {
                    0
                }
            }
            Err(_) => 0,
        };

        {
            let mut total = total_size.lock().unwrap();
            *total += size;
        }

        {
            // live output with mutex to avoid mixed printing
            let _lock = output_lock.lock().unwrap();
            println!("{:<12} {:>12} {}", size, humanize(size), path.display());
        }

        {
            let mut res_lock = results.lock().unwrap();
            res_lock.push((path, size));
        }
    });

    println!("---------------------------------------------------------------");
    let final_total = *total_size.lock().unwrap();
    println!("{:<12} {:>12} {}", final_total, humanize(final_total), "TOTAL");
    
    if args.sort {
        println!("\nSorted output by size descending:");
        let mut sorted = results.lock().unwrap();
        sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));
        for (path, size) in sorted.iter() {
            println!("{:<12} {:>12} {}", size, humanize(*size), path.display());
        }
    }
    
    println!("Elapsed: {:?}", start.elapsed());

    Ok(())
}

