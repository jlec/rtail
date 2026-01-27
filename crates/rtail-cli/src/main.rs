//! # rtail-cli
//!
//! Command-line interface for RTAIL - Rust implementation of multitail

use anyhow::{Context, Result};
use clap::Parser;
use rtail_config::{CliArgs, Config, TomlConfig};
use rtail_core::LineSource;
use rtail_filter::{schemes, FilterPipeline, FilterResult};
use rtail_watch::{FileWatcher, WatchConfig};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(name = "rtail")]
#[command(about = "Tail multiple files with filtering and coloring", long_about = None)]
struct Args {
    /// File(s) to tail
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Configuration file
    #[arg(short = 'c', long = "config")]
    config: Option<PathBuf>,

    /// Start reading from the beginning of the file
    #[arg(short = 'n', long)]
    from_beginning: bool,

    /// Follow file rotation (follow name, not descriptor)
    #[arg(short = 'F', long, default_value_t = true)]
    follow_name: bool,

    /// Color scheme to use
    #[arg(long = "color-scheme")]
    color_scheme: Option<String>,

    /// Positive filter (show only matching lines)
    #[arg(long = "filter", short = 'i')]
    filters: Vec<String>,

    /// Negative filter (exclude matching lines)
    #[arg(long = "exclude", short = 'e')]
    excludes: Vec<String>,

    /// Buffer lines (override config)
    #[arg(long = "buffer-lines")]
    buffer_lines: Option<usize>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Load configuration
    let config = load_config(&args)?;

    // Validate we have at least one file to tail
    if config.sources.is_empty() {
        anyhow::bail!("No files to tail. Specify files as arguments or in config file.");
    }

    // For Phase 2, only support single file tailing
    if config.sources.len() > 1 {
        println!("Note: Multi-file tailing will be implemented in Phase 3 (TUI).");
        println!("Tailing first file only for now.");
    }

    // Get first source (only file sources supported in Phase 2)
    let source_config = &config.sources[0];
    let (file_path, follow, from_beginning) = match source_config {
        rtail_config::SourceConfig::File {
            path,
            follow,
            from_beginning,
            ..
        } => (path, *follow, *from_beginning),
        _ => {
            anyhow::bail!("Only file sources are supported in Phase 2");
        }
    };

    // Configure file watching
    let watch_config = WatchConfig {
        follow_name: follow,
        from_beginning,
        retry_on_missing: true,
    };

    // Create file watcher
    let mut watcher = FileWatcher::with_config(file_path, watch_config)
        .await
        .context("Failed to create file watcher")?;

    // Set up filter pipeline
    let filter_pipeline = create_filter_pipeline(&config)?;

    println!(
        "Tailing file: {} ({})",
        file_path.display(),
        watcher.metadata().name
    );

    if !config.filters.is_empty() {
        println!("Positive filters: {:?}", config.filters);
    }
    if !config.excludes.is_empty() {
        println!("Negative filters: {:?}", config.excludes);
    }
    if let Some(ref scheme) = config.global.color_scheme {
        println!("Color scheme: {}", scheme);
    }

    // Set up Ctrl+C handler
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        let _ = tx.send(());
    });

    // Main loop: read, filter, and print lines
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
                        // Apply filters
                        match filter_pipeline.apply(&line) {
                            FilterResult::Show(_styled) => {
                                // Phase 2: Just print content (no coloring yet)
                                // Phase 3 will use styled.style for TUI coloring
                                println!("{}", line.content);
                            }
                            FilterResult::Suppress => {
                                // Line filtered out, skip
                            }
                        }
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

/// Load configuration from file and CLI args
fn load_config(args: &Args) -> Result<Config> {
    // Load config file if provided
    let mut config = if let Some(config_path) = &args.config {
        let toml_config = TomlConfig::from_file(config_path)
            .with_context(|| format!("Failed to load config from {}", config_path.display()))?;
        Config::from_toml(toml_config)
    } else {
        Config::default()
    };

    // Merge CLI args
    let cli_args = CliArgs {
        files: args.files.clone(),
        buffer_lines: args.buffer_lines,
        color_scheme: args.color_scheme.clone(),
        follow: args.follow_name,
        from_beginning: args.from_beginning,
        filters: args.filters.clone(),
        excludes: args.excludes.clone(),
    };

    config = config.merge_cli_args(cli_args);

    Ok(config)
}

/// Create filter pipeline from configuration
fn create_filter_pipeline(config: &Config) -> Result<FilterPipeline> {
    // Load color scheme
    let color_scheme = if let Some(ref scheme_name) = config.global.color_scheme {
        Arc::new(
            schemes::get_scheme(scheme_name)
                .with_context(|| format!("Failed to load color scheme '{}'", scheme_name))?,
        )
    } else {
        Arc::new(rtail_filter::ColorScheme::default())
    };

    // Create filter pipeline
    let pipeline = FilterPipeline::new(&config.filters, &config.excludes, color_scheme)
        .context("Failed to create filter pipeline")?;

    Ok(pipeline)
}
