//! # rtail-core
//!
//! Core types and traits for RTAIL - the foundational abstractions that all other crates depend on.
//!
//! This crate defines:
//! - `SourceId`: Unique identifier for log sources
//! - `LogLine`: A single log line with metadata
//! - `LineSource`: Trait for anything that produces log lines
//! - `SourceError`: Error types for source operations

#![warn(missing_docs)]
#![warn(clippy::all)]

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use thiserror::Error;

/// Unique identifier for a log source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceId(u32);

static NEXT_SOURCE_ID: AtomicU32 = AtomicU32::new(1);

impl SourceId {
    /// Create a new unique SourceId
    pub fn new() -> Self {
        Self(NEXT_SOURCE_ID.fetch_add(1, Ordering::SeqCst))
    }

    /// Get the numeric value
    pub fn as_u32(&self) -> u32 {
        self.0
    }
}

impl Default for SourceId {
    fn default() -> Self {
        Self::new()
    }
}

/// Type of log source
#[derive(Debug, Clone, PartialEq)]
pub enum SourceType {
    /// File source
    File {
        /// Path to file
        path: PathBuf,
        /// Follow filename (handle rotation)
        follow: bool,
    },
    /// Command output
    Command {
        /// Command to execute
        command: String,
        /// Command arguments
        args: Vec<String>,
    },
    /// Syslog network source
    Syslog {
        /// Protocol (TCP/UDP)
        protocol: Protocol,
        /// Bind address
        address: String,
    },
    /// Standard input
    Stdin,
}

/// Network protocol
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    /// TCP
    Tcp,
    /// UDP
    Udp,
}

/// Metadata about a log source
#[derive(Debug, Clone)]
pub struct SourceMetadata {
    /// Display name (filename, command, etc.)
    pub name: String,
    /// Source type
    pub source_type: SourceType,
    /// When this source was created
    pub created_at: DateTime<Utc>,
}

/// A single log line with metadata
#[derive(Debug, Clone)]
pub struct LogLine {
    /// When the line was received
    pub timestamp: DateTime<Utc>,
    /// Which source produced this line
    pub source_id: SourceId,
    /// Line content (zero-copy when possible)
    pub content: Cow<'static, str>,
    /// Raw bytes (for non-UTF8 lines)
    pub raw_bytes: Option<Vec<u8>>,
}

impl LogLine {
    /// Create a new LogLine
    pub fn new(source_id: SourceId, content: impl Into<Cow<'static, str>>) -> Self {
        Self {
            timestamp: Utc::now(),
            source_id,
            content: content.into(),
            raw_bytes: None,
        }
    }

    /// Create a LogLine with specific timestamp
    pub fn with_timestamp(
        source_id: SourceId,
        timestamp: DateTime<Utc>,
        content: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            timestamp,
            source_id,
            content: content.into(),
            raw_bytes: None,
        }
    }

    /// Get line length in bytes
    pub fn len(&self) -> usize {
        self.content.len()
    }

    /// Check if line is empty
    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }
}

/// Errors that can occur in line sources
#[derive(Debug, Error)]
pub enum SourceError {
    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// File not found
    #[error("File not found: {path}")]
    FileNotFound {
        /// File path
        path: PathBuf,
    },

    /// Permission denied
    #[error("Permission denied: {path}")]
    PermissionDenied {
        /// File path
        path: PathBuf,
    },

    /// Command failed
    #[error("Command failed with exit code {code}")]
    CommandFailed {
        /// Exit code
        code: i32,
    },

    /// Parse error
    #[error("Parse error: {0}")]
    ParseError(String),

    /// Connection error
    #[error("Connection error: {0}")]
    ConnectionError(String),
}

/// Core trait for anything that produces log lines
#[async_trait]
pub trait LineSource: Send {
    /// Fetch the next line (returns None on EOF/close)
    async fn next_line(&mut self) -> Result<Option<LogLine>, SourceError>;

    /// Unique identifier for this source
    fn source_id(&self) -> SourceId;

    /// Metadata about this source
    fn metadata(&self) -> &SourceMetadata;

    /// Pause line production (buffering may continue)
    async fn pause(&mut self) -> Result<(), SourceError> {
        // Default implementation: do nothing
        Ok(())
    }

    /// Resume line production
    async fn resume(&mut self) -> Result<(), SourceError> {
        // Default implementation: do nothing
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_source_id_uniqueness() {
        let id1 = SourceId::new();
        let id2 = SourceId::new();
        let id3 = SourceId::new();

        // Each ID should be unique
        assert_ne!(id1, id2);
        assert_ne!(id2, id3);
        assert_ne!(id1, id3);

        // Should be incrementing
        assert!(id2.as_u32() > id1.as_u32());
        assert!(id3.as_u32() > id2.as_u32());
    }

    #[test]
    fn test_source_id_many_unique() {
        let mut ids = HashSet::new();
        for _ in 0..1000 {
            let id = SourceId::new();
            assert!(ids.insert(id), "Duplicate SourceId generated");
        }
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn test_log_line_creation() {
        let source_id = SourceId::new();
        let line = LogLine::new(source_id, "test line");

        assert_eq!(line.source_id, source_id);
        assert_eq!(line.content, "test line");
        assert_eq!(line.len(), 9);
        assert!(!line.is_empty());
        assert!(line.raw_bytes.is_none());
    }

    #[test]
    fn test_log_line_with_timestamp() {
        let source_id = SourceId::new();
        let timestamp = Utc::now();
        let line = LogLine::with_timestamp(source_id, timestamp, "test");

        assert_eq!(line.timestamp, timestamp);
        assert_eq!(line.content, "test");
    }

    #[test]
    fn test_log_line_empty() {
        let source_id = SourceId::new();
        let line = LogLine::new(source_id, "");

        assert!(line.is_empty());
        assert_eq!(line.len(), 0);
    }

    #[test]
    fn test_log_line_zero_copy() {
        let source_id = SourceId::new();
        let static_str: &'static str = "static content";
        let line = LogLine::new(source_id, static_str);

        // Content should be borrowed (zero-copy)
        assert!(matches!(line.content, Cow::Borrowed(_)));
    }

    #[test]
    fn test_log_line_owned() {
        let source_id = SourceId::new();
        let owned_string = String::from("owned content");
        let line = LogLine::new(source_id, owned_string);

        // Content should be owned
        assert!(matches!(line.content, Cow::Owned(_)));
    }

    #[test]
    fn test_source_metadata() {
        let metadata = SourceMetadata {
            name: "test.log".to_string(),
            source_type: SourceType::File {
                path: PathBuf::from("/var/log/test.log"),
                follow: true,
            },
            created_at: Utc::now(),
        };

        assert_eq!(metadata.name, "test.log");
        if let SourceType::File { path, follow } = &metadata.source_type {
            assert_eq!(path, &PathBuf::from("/var/log/test.log"));
            assert!(follow);
        } else {
            panic!("Expected File source type");
        }
    }

    #[test]
    fn test_source_type_variants() {
        // File type
        let file_type = SourceType::File {
            path: PathBuf::from("/var/log/syslog"),
            follow: true,
        };
        assert!(matches!(file_type, SourceType::File { .. }));

        // Command type
        let cmd_type = SourceType::Command {
            command: "docker".to_string(),
            args: vec!["logs".to_string(), "-f".to_string()],
        };
        assert!(matches!(cmd_type, SourceType::Command { .. }));

        // Syslog type
        let syslog_type = SourceType::Syslog {
            protocol: Protocol::Udp,
            address: "0.0.0.0:514".to_string(),
        };
        assert!(matches!(syslog_type, SourceType::Syslog { .. }));

        // Stdin type
        let stdin_type = SourceType::Stdin;
        assert!(matches!(stdin_type, SourceType::Stdin));
    }

    #[test]
    fn test_protocol() {
        let tcp = Protocol::Tcp;
        let udp = Protocol::Udp;

        assert_ne!(tcp, udp);
        assert_eq!(tcp, Protocol::Tcp);
        assert_eq!(udp, Protocol::Udp);
    }

    #[test]
    fn test_source_error_display() {
        let io_err = SourceError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "file not found",
        ));
        assert!(io_err.to_string().contains("I/O error"));

        let file_not_found = SourceError::FileNotFound {
            path: PathBuf::from("/tmp/missing.log"),
        };
        assert!(file_not_found.to_string().contains("File not found"));
        assert!(file_not_found.to_string().contains("/tmp/missing.log"));

        let cmd_failed = SourceError::CommandFailed { code: 127 };
        assert!(cmd_failed.to_string().contains("Command failed"));
        assert!(cmd_failed.to_string().contains("127"));
    }

    // Test mock implementation of LineSource
    struct MockLineSource {
        source_id: SourceId,
        metadata: SourceMetadata,
        lines: Vec<String>,
        current: usize,
    }

    impl MockLineSource {
        fn new(lines: Vec<String>) -> Self {
            let source_id = SourceId::new();
            Self {
                source_id,
                metadata: SourceMetadata {
                    name: "mock".to_string(),
                    source_type: SourceType::Stdin,
                    created_at: Utc::now(),
                },
                lines,
                current: 0,
            }
        }
    }

    #[async_trait]
    impl LineSource for MockLineSource {
        async fn next_line(&mut self) -> Result<Option<LogLine>, SourceError> {
            if self.current < self.lines.len() {
                let line = LogLine::new(self.source_id, self.lines[self.current].clone());
                self.current += 1;
                Ok(Some(line))
            } else {
                Ok(None)
            }
        }

        fn source_id(&self) -> SourceId {
            self.source_id
        }

        fn metadata(&self) -> &SourceMetadata {
            &self.metadata
        }
    }

    #[tokio::test]
    async fn test_line_source_trait() {
        let mut source = MockLineSource::new(vec![
            "line 1".to_string(),
            "line 2".to_string(),
            "line 3".to_string(),
        ]);

        // Read first line
        let line1 = source.next_line().await.unwrap().unwrap();
        assert_eq!(line1.content, "line 1");

        // Read second line
        let line2 = source.next_line().await.unwrap().unwrap();
        assert_eq!(line2.content, "line 2");

        // Read third line
        let line3 = source.next_line().await.unwrap().unwrap();
        assert_eq!(line3.content, "line 3");

        // EOF
        let eof = source.next_line().await.unwrap();
        assert!(eof.is_none());
    }

    #[tokio::test]
    async fn test_line_source_pause_resume() {
        let mut source = MockLineSource::new(vec!["line 1".to_string()]);

        // Default implementations should not error
        source.pause().await.unwrap();
        source.resume().await.unwrap();
    }
}
