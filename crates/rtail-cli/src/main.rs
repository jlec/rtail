//! # rtail-cli
//!
//! Command-line interface for RTAIL - Rust implementation of multitail

use anyhow::{Context, Result};
use clap::Parser;
use rtail_core::LineSource;
use rtail_watch::{FileWatcher, WatchConfig};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "rtail")]
#[command(about = "Tail multiple files with filtering and coloring", long_about = None)]
struct Args {
    /// File to tail
    #[arg(value_name = "FILE")]
    file: PathBuf,

    /// Start reading from the beginning of the file
    #[arg(short = 'n', long)]
    from_beginning: bool,

    /// Follow file rotation (follow name, not descriptor)
    #[arg(short = 'F', long, default_value_t = true)]
    follow_name: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Configure file watching
    let config = WatchConfig {
        follow_name: args.follow_name,
        from_beginning: args.from_beginning,
        retry_on_missing: true,
    };

    // Create file watcher
    let mut watcher = FileWatcher::with_config(&args.file, config)
        .await
        .context("Failed to create file watcher")?;

    println!(
        "Tailing file: {} ({})",
        args.file.display(),
        watcher.metadata().name
    );

    // Set up Ctrl+C handler
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        let _ = tx.send(());
    });

    // Main loop: read and print lines
    loop {
        tokio::select! {
            // Check for Ctrl+C
            _ = rx.recv() => {
                println!("\nReceived Ctrl+C, exiting...");
                break;
            }
            // Read next line with timeout
            result = tokio::time::timeout(
                tokio::time::Duration::from_millis(100),
                watcher.next_line()
            ) => {
                match result {
                    Ok(Ok(Some(line))) => {
                        println!("{}", line.content);
                    }
                    Ok(Ok(None)) => {
                        // EOF or no new lines, continue waiting
                        continue;
                    }
                    Ok(Err(e)) => {
                        eprintln!("Error reading line: {}", e);
                        break;
                    }
                    Err(_) => {
                        // Timeout, continue waiting
                        continue;
                    }
                }
            }
        }
    }

    Ok(())
}
