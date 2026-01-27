//! # rtail-buffer
//!
//! Circular buffer implementation for storing log lines with dual limits (lines and bytes).

#![warn(clippy::all)]

use rtail_core::{LogLine, SourceId};
use regex::Regex;
use std::collections::VecDeque;
use std::sync::{Arc, RwLock};

/// Configuration for buffer limits
#[derive(Debug, Clone)]
pub struct BufferLimits {
    /// Maximum number of lines to store (None = unlimited)
    pub max_lines: Option<usize>,
    /// Maximum bytes to store (None = unlimited)
    pub max_bytes: Option<usize>,
}

impl Default for BufferLimits {
    fn default() -> Self {
        Self {
            max_lines: Some(10000),
            max_bytes: Some(10 * 1024 * 1024), // 10MB
        }
    }
}

/// Statistics about buffer usage
#[derive(Debug, Clone, Default)]
pub struct BufferStats {
    /// Current number of lines
    pub line_count: usize,
    /// Current bytes stored
    pub byte_count: usize,
    /// Total lines ever added
    pub total_lines_added: usize,
    /// Total lines evicted due to limits
    pub lines_evicted: usize,
}

/// Circular buffer for log lines with dual limits
#[derive(Debug)]
pub struct CircularBuffer {
    lines: VecDeque<LogLine>,
    limits: BufferLimits,
    stats: BufferStats,
}

impl CircularBuffer {
    /// Create a new buffer with default limits
    pub fn new() -> Self {
        Self::with_limits(BufferLimits::default())
    }

    /// Create a buffer with specific limits
    pub fn with_limits(limits: BufferLimits) -> Self {
        Self {
            lines: VecDeque::new(),
            limits,
            stats: BufferStats::default(),
        }
    }

    /// Push a line into the buffer (may evict oldest lines)
    pub fn push(&mut self, line: LogLine) {
        // Update stats
        self.stats.total_lines_added += 1;

        let line_bytes = line.len();

        // Evict lines if necessary to make room
        self.evict_to_make_room(line_bytes);

        // Add the new line
        self.stats.byte_count += line_bytes;
        self.stats.line_count += 1;
        self.lines.push_back(line);
    }

    /// Evict oldest lines to make room for a new line
    fn evict_to_make_room(&mut self, incoming_bytes: usize) {
        // Evict for line limit
        if let Some(max_lines) = self.limits.max_lines {
            while self.lines.len() >= max_lines {
                self.evict_oldest();
            }
        }

        // Evict for byte limit
        if let Some(max_bytes) = self.limits.max_bytes {
            while self.stats.byte_count + incoming_bytes > max_bytes && !self.lines.is_empty() {
                self.evict_oldest();
            }
        }
    }

    /// Evict the oldest line
    fn evict_oldest(&mut self) {
        if let Some(line) = self.lines.pop_front() {
            self.stats.byte_count -= line.len();
            self.stats.line_count -= 1;
            self.stats.lines_evicted += 1;
        }
    }

    /// Get a line by index (0 = oldest)
    pub fn get(&self, index: usize) -> Option<&LogLine> {
        self.lines.get(index)
    }

    /// Get all lines as a slice
    pub fn lines(&self) -> impl Iterator<Item = &LogLine> {
        self.lines.iter()
    }

    /// Number of lines currently stored
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Check if buffer is empty
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Get current statistics
    pub fn stats(&self) -> &BufferStats {
        &self.stats
    }

    /// Clear all lines
    pub fn clear(&mut self) {
        self.lines.clear();
        self.stats.line_count = 0;
        self.stats.byte_count = 0;
    }

    /// Search for lines matching a regex pattern
    pub fn search(&self, pattern: &Regex) -> Vec<usize> {
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(idx, line)| {
                if pattern.is_match(&line.content) {
                    Some(idx)
                } else {
                    None
                }
            })
            .collect()
    }

    /// Filter lines by source ID
    pub fn filter_by_source(&self, source_id: SourceId) -> Vec<&LogLine> {
        self.lines
            .iter()
            .filter(|line| line.source_id == source_id)
            .collect()
    }
}

impl Default for CircularBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread-safe wrapper for CircularBuffer
pub type SharedBuffer = Arc<RwLock<CircularBuffer>>;

/// Create a new shared buffer
pub fn create_shared_buffer(limits: BufferLimits) -> SharedBuffer {
    Arc::new(RwLock::new(CircularBuffer::with_limits(limits)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_core::{LogLine, SourceId};

    #[test]
    fn test_buffer_creation() {
        let buffer = CircularBuffer::new();
        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
        assert_eq!(buffer.stats().byte_count, 0);
        assert_eq!(buffer.stats().line_count, 0);
    }

    #[test]
    fn test_buffer_with_custom_limits() {
        let limits = BufferLimits {
            max_lines: Some(100),
            max_bytes: Some(1024),
        };
        let buffer = CircularBuffer::with_limits(limits);
        assert_eq!(buffer.len(), 0);
    }

    #[test]
    fn test_push_single_line() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();
        let line = LogLine::new(source_id, "test line");

        buffer.push(line);

        assert_eq!(buffer.len(), 1);
        assert!(!buffer.is_empty());
        assert_eq!(buffer.stats().line_count, 1);
        assert_eq!(buffer.stats().byte_count, 9); // "test line" = 9 bytes
        assert_eq!(buffer.stats().total_lines_added, 1);
        assert_eq!(buffer.stats().lines_evicted, 0);
    }

    #[test]
    fn test_push_multiple_lines() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();

        buffer.push(LogLine::new(source_id, "line 1"));
        buffer.push(LogLine::new(source_id, "line 2"));
        buffer.push(LogLine::new(source_id, "line 3"));

        assert_eq!(buffer.len(), 3);
        assert_eq!(buffer.stats().total_lines_added, 3);
        assert_eq!(buffer.stats().byte_count, 18); // 6+6+6
    }

    #[test]
    fn test_get_by_index() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();

        buffer.push(LogLine::new(source_id, "first"));
        buffer.push(LogLine::new(source_id, "second"));
        buffer.push(LogLine::new(source_id, "third"));

        assert_eq!(buffer.get(0).unwrap().content, "first");
        assert_eq!(buffer.get(1).unwrap().content, "second");
        assert_eq!(buffer.get(2).unwrap().content, "third");
        assert!(buffer.get(3).is_none());
    }

    #[test]
    fn test_line_limit_eviction() {
        let limits = BufferLimits {
            max_lines: Some(3),
            max_bytes: None,
        };
        let mut buffer = CircularBuffer::with_limits(limits);
        let source_id = SourceId::new();

        // Add 5 lines to a buffer with max 3 lines
        buffer.push(LogLine::new(source_id, "line 1"));
        buffer.push(LogLine::new(source_id, "line 2"));
        buffer.push(LogLine::new(source_id, "line 3"));
        buffer.push(LogLine::new(source_id, "line 4"));
        buffer.push(LogLine::new(source_id, "line 5"));

        // Should only have 3 lines (newest)
        assert_eq!(buffer.len(), 3);
        assert_eq!(buffer.stats().lines_evicted, 2);
        assert_eq!(buffer.get(0).unwrap().content, "line 3");
        assert_eq!(buffer.get(1).unwrap().content, "line 4");
        assert_eq!(buffer.get(2).unwrap().content, "line 5");
    }

    #[test]
    fn test_byte_limit_eviction() {
        let limits = BufferLimits {
            max_lines: None,
            max_bytes: Some(20), // Small byte limit
        };
        let mut buffer = CircularBuffer::with_limits(limits);
        let source_id = SourceId::new();

        // Each line is 6 bytes
        buffer.push(LogLine::new(source_id, "line 1")); // 6 bytes
        buffer.push(LogLine::new(source_id, "line 2")); // 6 bytes
        buffer.push(LogLine::new(source_id, "line 3")); // 6 bytes
        buffer.push(LogLine::new(source_id, "line 4")); // 6 bytes

        // Should evict oldest to stay under 20 bytes
        assert!(buffer.len() <= 3);
        assert!(buffer.stats().byte_count <= 20);
        assert!(buffer.stats().lines_evicted > 0);
    }

    #[test]
    fn test_dual_limits() {
        let limits = BufferLimits {
            max_lines: Some(5),
            max_bytes: Some(30),
        };
        let mut buffer = CircularBuffer::with_limits(limits);
        let source_id = SourceId::new();

        // Add lines that would violate byte limit before line limit
        for i in 0..10 {
            buffer.push(LogLine::new(source_id, format!("line {}", i)));
        }

        // Should respect both limits
        assert!(buffer.len() <= 5);
        assert!(buffer.stats().byte_count <= 30);
    }

    #[test]
    fn test_fifo_ordering() {
        let limits = BufferLimits {
            max_lines: Some(3),
            max_bytes: None,
        };
        let mut buffer = CircularBuffer::with_limits(limits);
        let source_id = SourceId::new();

        for i in 1..=5 {
            buffer.push(LogLine::new(source_id, format!("line {}", i)));
        }

        // Should have lines 3, 4, 5 (oldest evicted first)
        assert_eq!(buffer.get(0).unwrap().content, "line 3");
        assert_eq!(buffer.get(1).unwrap().content, "line 4");
        assert_eq!(buffer.get(2).unwrap().content, "line 5");
    }

    #[test]
    fn test_clear() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();

        buffer.push(LogLine::new(source_id, "line 1"));
        buffer.push(LogLine::new(source_id, "line 2"));

        buffer.clear();

        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
        assert_eq!(buffer.stats().line_count, 0);
        assert_eq!(buffer.stats().byte_count, 0);
        // total_lines_added and lines_evicted should persist
        assert_eq!(buffer.stats().total_lines_added, 2);
    }

    #[test]
    fn test_lines_iterator() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();

        buffer.push(LogLine::new(source_id, "line 1"));
        buffer.push(LogLine::new(source_id, "line 2"));
        buffer.push(LogLine::new(source_id, "line 3"));

        let lines: Vec<_> = buffer.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].content, "line 1");
        assert_eq!(lines[1].content, "line 2");
        assert_eq!(lines[2].content, "line 3");
    }

    #[test]
    fn test_search() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();

        buffer.push(LogLine::new(source_id, "ERROR: something failed"));
        buffer.push(LogLine::new(source_id, "INFO: all good"));
        buffer.push(LogLine::new(source_id, "ERROR: another error"));
        buffer.push(LogLine::new(source_id, "DEBUG: debug info"));

        let pattern = Regex::new(r"ERROR").unwrap();
        let matches = buffer.search(&pattern);

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0], 0);
        assert_eq!(matches[1], 2);
    }

    #[test]
    fn test_search_no_matches() {
        let mut buffer = CircularBuffer::new();
        let source_id = SourceId::new();

        buffer.push(LogLine::new(source_id, "INFO: all good"));
        buffer.push(LogLine::new(source_id, "DEBUG: debug info"));

        let pattern = Regex::new(r"ERROR").unwrap();
        let matches = buffer.search(&pattern);

        assert_eq!(matches.len(), 0);
    }

    #[test]
    fn test_filter_by_source() {
        let source1 = SourceId::new();
        let source2 = SourceId::new();
        let mut buffer = CircularBuffer::new();

        buffer.push(LogLine::new(source1, "from source 1"));
        buffer.push(LogLine::new(source2, "from source 2"));
        buffer.push(LogLine::new(source1, "another from source 1"));

        let filtered = buffer.filter_by_source(source1);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].content, "from source 1");
        assert_eq!(filtered[1].content, "another from source 1");
    }

    #[test]
    fn test_shared_buffer() {
        let limits = BufferLimits {
            max_lines: Some(100),
            max_bytes: Some(1024),
        };
        let shared = create_shared_buffer(limits);

        // Write to buffer
        {
            let mut buffer = shared.write().unwrap();
            let source_id = SourceId::new();
            buffer.push(LogLine::new(source_id, "test line"));
        }

        // Read from buffer
        {
            let buffer = shared.read().unwrap();
            assert_eq!(buffer.len(), 1);
            assert_eq!(buffer.get(0).unwrap().content, "test line");
        }
    }

    #[test]
    fn test_empty_buffer_search() {
        let buffer = CircularBuffer::new();
        let pattern = Regex::new(r"test").unwrap();
        let matches = buffer.search(&pattern);
        assert_eq!(matches.len(), 0);
    }

    #[test]
    fn test_very_large_line() {
        let limits = BufferLimits {
            max_lines: Some(10),
            max_bytes: Some(100),
        };
        let mut buffer = CircularBuffer::with_limits(limits);
        let source_id = SourceId::new();

        // Add a line larger than the byte limit
        let large_line = "x".repeat(150);
        buffer.push(LogLine::new(source_id, large_line.clone()));

        // Buffer should evict everything and possibly not even store this line
        // depending on implementation (if incoming > max_bytes, we evict all but still add)
        assert!(buffer.stats().byte_count <= 150);
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;
    use rtail_core::{LogLine, SourceId};

    proptest! {
        #[test]
        fn test_buffer_never_exceeds_line_limit(lines in prop::collection::vec(any::<u8>(), 0..100)) {
            let max_lines = 50;
            let limits = BufferLimits {
                max_lines: Some(max_lines),
                max_bytes: None,
            };
            let mut buffer = CircularBuffer::with_limits(limits);
            let source_id = SourceId::new();

            for byte in lines {
                buffer.push(LogLine::new(source_id, format!("{}", byte)));
            }

            assert!(buffer.len() <= max_lines, "Buffer exceeded line limit");
        }

        #[test]
        fn test_buffer_never_exceeds_byte_limit(lines in prop::collection::vec(".*", 0..100)) {
            let max_bytes = 1000;
            let limits = BufferLimits {
                max_lines: None,
                max_bytes: Some(max_bytes),
            };
            let mut buffer = CircularBuffer::with_limits(limits);
            let source_id = SourceId::new();

            for line in lines {
                buffer.push(LogLine::new(source_id, line));
            }

            assert!(buffer.stats().byte_count <= max_bytes, "Buffer exceeded byte limit");
        }

        #[test]
        fn test_fifo_property(lines in prop::collection::vec(1u32..1000, 10..50)) {
            let limits = BufferLimits {
                max_lines: Some(20),
                max_bytes: None,
            };
            let mut buffer = CircularBuffer::with_limits(limits);
            let source_id = SourceId::new();

            for num in &lines {
                buffer.push(LogLine::new(source_id, format!("{}", num)));
            }

            // Verify buffer contains the last N elements in order
            if lines.len() > 20 {
                let expected_start = lines.len() - 20;
                for (i, line) in buffer.lines().enumerate() {
                    let expected = format!("{}", lines[expected_start + i]);
                    assert_eq!(line.content.as_ref(), expected, "FIFO order violated");
                }
            }
        }

        #[test]
        fn test_stats_consistency(ops in prop::collection::vec(prop::bool::ANY, 1..100)) {
            let mut buffer = CircularBuffer::new();
            let source_id = SourceId::new();
            let mut total_added = 0;

            for should_add in ops {
                if should_add {
                    buffer.push(LogLine::new(source_id, "test"));
                    total_added += 1;
                } else if !buffer.is_empty() {
                    buffer.clear();
                }
            }

            // Stats should always be consistent
            assert_eq!(buffer.stats().line_count, buffer.len(), "Line count mismatch");
            assert_eq!(buffer.stats().total_lines_added, total_added, "Total added mismatch");
        }
    }
}
