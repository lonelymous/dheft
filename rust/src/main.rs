use clap::Parser;
use rayon::prelude::*;
use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Fast, parallel directory size summarizer with live output
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to directory to scan
    #[arg(default_value = ".")]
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

fn dir_size_parallel(path: &Path, follow: bool) -> u128 {
    // Read the directory; if it fails (permission denied), return 0
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return 0,
    };

    // fs::read_dir returns an iterator, which is serial.
    // Collecting into a Vec allows Rayon to split the work chunks in parallel.
    let paths: Vec<_> = entries.filter_map(Result::ok).collect();

    paths.into_par_iter().map(|entry| {
        // Check metadata
        let meta = if follow {
            fs::metadata(entry.path())
        } else {
            entry.metadata()
        };

        match meta {
            Ok(md) => {
                if md.is_dir() {
                    // RECURSION: This allows Rayon to steal this work
                    dir_size_parallel(&entry.path(), follow)
                } else {
                    md.len() as u128
                }
            }
            Err(_) => 0,
        }
    }).sum()
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    // Initialize thread pool manually if requested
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

    // Initial read of the root folder
    let children: Vec<DirEntry> = fs::read_dir(&root)?
        .filter_map(Result::ok)
        .collect();

    let total_size = Mutex::new(0u128);
    let output_lock = Mutex::new(());
    let results = Arc::new(Mutex::new(Vec::new()));

    // Top-level parallel loop
    children.par_iter().for_each(|d| {
        let path = d.path();
        
        // Calculate size using the new parallel function
        let size = if let Ok(md) = d.metadata() {
            if md.is_file() {
                md.len() as u128
            } else if md.is_dir() {
                // Call the new recursive function
                dir_size_parallel(&path, args.follow)
            } else {
                0
            }
        } else {
            0
        };

        {
            let mut total = total_size.lock().unwrap();
            *total += size;
        }

        {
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

