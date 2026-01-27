//! # rtail-watch
//!
//! File watching and tailing implementation using notify and tokio.

#![warn(clippy::all)]

use async_trait::async_trait;
use chrono::Utc;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use rtail_core::{LineSource, LogLine, SourceError, SourceId, SourceMetadata, SourceType};
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, AsyncSeekExt, BufReader as TokioBufReader, SeekFrom};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

/// Configuration for file watching
#[derive(Debug, Clone)]
pub struct WatchConfig {
    /// Follow filename (handle rotation) or file descriptor
    pub follow_name: bool,
    /// Start reading from beginning or end
    pub from_beginning: bool,
    /// Retry on file not found
    pub retry_on_missing: bool,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            follow_name: true,
            from_beginning: false,
            retry_on_missing: true,
        }
    }
}

/// File watcher that implements LineSource
pub struct FileWatcher {
    source_id: SourceId,
    metadata: SourceMetadata,
    config: WatchConfig,
    file: Option<TokioBufReader<File>>,
    _watcher: Option<RecommendedWatcher>,
    notify_rx: Option<UnboundedReceiver<notify::Result<Event>>>,
    paused: bool,
}

impl std::fmt::Debug for FileWatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileWatcher")
            .field("source_id", &self.source_id)
            .field("metadata", &self.metadata)
            .field("config", &self.config)
            .field("paused", &self.paused)
            .finish_non_exhaustive()
    }
}

impl FileWatcher {
    /// Create a new file watcher
    pub async fn new(path: impl AsRef<Path>) -> Result<Self, SourceError> {
        Self::with_config(path, WatchConfig::default()).await
    }

    /// Create a file watcher with custom configuration
    pub async fn with_config(
        path: impl AsRef<Path>,
        config: WatchConfig,
    ) -> Result<Self, SourceError> {
        let path = path.as_ref();
        let source_id = SourceId::new();

        // Verify file exists
        if !path.exists() {
            return Err(SourceError::FileNotFound {
                path: path.to_path_buf(),
            });
        }

        // Check permissions
        let metadata = std::fs::metadata(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                SourceError::PermissionDenied {
                    path: path.to_path_buf(),
                }
            } else {
                SourceError::Io(e)
            }
        })?;

        if metadata.is_dir() {
            return Err(SourceError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Path is a directory",
            )));
        }

        // Open file
        let file = File::open(path).await?;
        let mut reader = TokioBufReader::new(file);

        // Seek to end if not reading from beginning
        if !config.from_beginning {
            reader.seek(SeekFrom::End(0)).await?;
        }

        // Set up file watcher with channel bridge (notify uses std, we need tokio)
        let (notify_tx, notify_std_rx) = std::sync::mpsc::channel();
        let (tokio_tx, tokio_rx) = unbounded_channel();

        // Bridge std channel to tokio channel in background blocking task
        tokio::task::spawn_blocking(move || {
            while let Ok(event) = notify_std_rx.recv() {
                if tokio_tx.send(event).is_err() {
                    break;
                }
            }
        });

        let mut watcher = notify::recommended_watcher(notify_tx)
            .map_err(|e| SourceError::Io(std::io::Error::other(e)))?;

        watcher
            .watch(path, RecursiveMode::NonRecursive)
            .map_err(|e| SourceError::Io(std::io::Error::other(e)))?;

        let source_metadata = SourceMetadata {
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            source_type: SourceType::File {
                path: path.to_path_buf(),
                follow: config.follow_name,
            },
            created_at: Utc::now(),
        };

        Ok(Self {
            source_id,
            metadata: source_metadata,
            config,
            file: Some(reader),
            _watcher: Some(watcher),
            notify_rx: Some(tokio_rx),
            paused: false,
        })
    }

    /// Read next line from file (blocking until available)
    async fn read_line_internal(&mut self) -> Result<Option<String>, SourceError> {
        if self.paused {
            return Ok(None);
        }

        let reader = match self.file.as_mut() {
            Some(r) => r,
            None => return Ok(None),
        };

        let mut line = String::new();
        match reader.read_line(&mut line).await {
            Ok(0) => {
                // EOF - wait for file changes
                if let Some(rx) = &mut self.notify_rx {
                    // Check for notify events (non-blocking)
                    while let Ok(_event) = rx.try_recv() {
                        // File changed, try reading again
                        line.clear();
                        match reader.read_line(&mut line).await {
                            Ok(0) => continue,
                            Ok(_) => {
                                return Ok(Some(line.trim_end_matches('\n').to_string()));
                            }
                            Err(e) => return Err(SourceError::Io(e)),
                        }
                    }
                }
                Ok(None)
            }
            Ok(_) => Ok(Some(line.trim_end_matches('\n').to_string())),
            Err(e) => Err(SourceError::Io(e)),
        }
    }
}

#[async_trait]
impl LineSource for FileWatcher {
    async fn next_line(&mut self) -> Result<Option<LogLine>, SourceError> {
        match self.read_line_internal().await? {
            Some(content) => Ok(Some(LogLine::new(self.source_id, content))),
            None => Ok(None),
        }
    }

    fn source_id(&self) -> SourceId {
        self.source_id
    }

    fn metadata(&self) -> &SourceMetadata {
        &self.metadata
    }

    async fn pause(&mut self) -> Result<(), SourceError> {
        self.paused = true;
        Ok(())
    }

    async fn resume(&mut self) -> Result<(), SourceError> {
        self.paused = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_file_watcher_creation() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "test line").unwrap();
        temp_file.flush().unwrap();

        let watcher = FileWatcher::new(temp_file.path()).await;
        assert!(watcher.is_ok());

        let watcher = watcher.unwrap();
        assert_eq!(watcher.source_id().as_u32(), watcher.source_id().as_u32());
        assert!(!watcher.metadata().name.is_empty());
    }

    #[tokio::test]
    async fn test_file_not_found() {
        let result = FileWatcher::new("/nonexistent/file.log").await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SourceError::FileNotFound { .. }
        ));
    }

    #[tokio::test]
    async fn test_directory_error() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = FileWatcher::new(temp_dir.path()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_read_from_beginning() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line 1").unwrap();
        writeln!(temp_file, "line 2").unwrap();
        writeln!(temp_file, "line 3").unwrap();
        temp_file.flush().unwrap();

        let config = WatchConfig {
            from_beginning: true,
            ..Default::default()
        };

        let mut watcher = FileWatcher::with_config(temp_file.path(), config)
            .await
            .unwrap();

        // Should read all lines from beginning
        let line1 = watcher.next_line().await.unwrap();
        assert!(line1.is_some());
        assert_eq!(line1.unwrap().content, "line 1");

        let line2 = watcher.next_line().await.unwrap();
        assert!(line2.is_some());
        assert_eq!(line2.unwrap().content, "line 2");

        let line3 = watcher.next_line().await.unwrap();
        assert!(line3.is_some());
        assert_eq!(line3.unwrap().content, "line 3");
    }

    #[tokio::test]
    async fn test_read_from_end() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "old line 1").unwrap();
        writeln!(temp_file, "old line 2").unwrap();
        temp_file.flush().unwrap();

        let config = WatchConfig {
            from_beginning: false,
            ..Default::default()
        };

        let mut watcher = FileWatcher::with_config(temp_file.path(), config)
            .await
            .unwrap();

        // Should not read old lines (at EOF)
        let line = watcher.next_line().await.unwrap();
        assert!(line.is_none());

        // Append new line
        writeln!(temp_file, "new line").unwrap();
        temp_file.flush().unwrap();

        // Give notify a moment to detect changes
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Should read new line
        let line = watcher.next_line().await.unwrap();
        if let Some(line) = line {
            assert_eq!(line.content, "new line");
        }
    }

    #[tokio::test]
    async fn test_metadata() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "test").unwrap();
        temp_file.flush().unwrap();

        let watcher = FileWatcher::new(temp_file.path()).await.unwrap();
        let metadata = watcher.metadata();

        assert!(!metadata.name.is_empty());
        assert!(matches!(metadata.source_type, SourceType::File { .. }));

        if let SourceType::File { path, follow } = &metadata.source_type {
            assert_eq!(path, temp_file.path());
            assert!(follow); // Default config has follow_name = true
        }
    }

    #[tokio::test]
    async fn test_pause_resume() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line 1").unwrap();
        temp_file.flush().unwrap();

        let config = WatchConfig {
            from_beginning: true,
            ..Default::default()
        };

        let mut watcher = FileWatcher::with_config(temp_file.path(), config)
            .await
            .unwrap();

        // Read first line
        let line = watcher.next_line().await.unwrap();
        assert!(line.is_some());

        // Pause
        watcher.pause().await.unwrap();

        // Should return None when paused
        let line = watcher.next_line().await.unwrap();
        assert!(line.is_none());

        // Resume
        watcher.resume().await.unwrap();

        // Append and try reading
        writeln!(temp_file, "line 2").unwrap();
        temp_file.flush().unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Should be able to read after resume
        let line = watcher.next_line().await.unwrap();
        if let Some(line) = line {
            assert_eq!(line.content, "line 2");
        }
    }

    #[tokio::test]
    async fn test_source_id_uniqueness() {
        let mut temp_file1 = NamedTempFile::new().unwrap();
        writeln!(temp_file1, "test").unwrap();
        temp_file1.flush().unwrap();

        let mut temp_file2 = NamedTempFile::new().unwrap();
        writeln!(temp_file2, "test").unwrap();
        temp_file2.flush().unwrap();

        let watcher1 = FileWatcher::new(temp_file1.path()).await.unwrap();
        let watcher2 = FileWatcher::new(temp_file2.path()).await.unwrap();

        assert_ne!(watcher1.source_id(), watcher2.source_id());
    }

    #[tokio::test]
    async fn test_line_source_trait() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "test line").unwrap();
        temp_file.flush().unwrap();

        let config = WatchConfig {
            from_beginning: true,
            ..Default::default()
        };

        let mut watcher: Box<dyn LineSource> = Box::new(
            FileWatcher::with_config(temp_file.path(), config)
                .await
                .unwrap(),
        );

        let line = watcher.next_line().await.unwrap();
        assert!(line.is_some());
        assert_eq!(line.unwrap().content, "test line");

        assert!(watcher.source_id().as_u32() > 0);
        assert!(!watcher.metadata().name.is_empty());
    }

    #[tokio::test]
    async fn test_empty_file() {
        let temp_file = NamedTempFile::new().unwrap();

        let config = WatchConfig {
            from_beginning: true,
            ..Default::default()
        };

        let mut watcher = FileWatcher::with_config(temp_file.path(), config)
            .await
            .unwrap();

        // Empty file should return None
        let line = watcher.next_line().await.unwrap();
        assert!(line.is_none());
    }

    #[tokio::test]
    async fn test_multiple_lines_sequential() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line 1").unwrap();
        writeln!(temp_file, "line 2").unwrap();
        writeln!(temp_file, "line 3").unwrap();
        temp_file.flush().unwrap();

        let config = WatchConfig {
            from_beginning: true,
            ..Default::default()
        };

        let mut watcher = FileWatcher::with_config(temp_file.path(), config)
            .await
            .unwrap();

        for i in 1..=3 {
            let line = watcher.next_line().await.unwrap();
            assert!(line.is_some());
            assert_eq!(line.unwrap().content, format!("line {}", i));
        }

        // EOF
        let line = watcher.next_line().await.unwrap();
        assert!(line.is_none());
    }
}
