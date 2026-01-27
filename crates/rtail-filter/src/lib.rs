//! # rtail-filter
//!
//! Regex-based filtering and colorization engine.

#![warn(clippy::all)]

pub mod schemes;

use regex::{Regex, RegexSet};
use rtail_core::LogLine;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;

/// Errors that can occur during filtering
#[derive(Debug, Error)]
pub enum FilterError {
    /// Invalid regex pattern
    #[error("Invalid regex pattern: {0}")]
    InvalidRegex(#[from] regex::Error),
}

/// Result of applying filters to a line
#[derive(Debug, Clone)]
pub enum FilterResult {
    /// Line should be shown with optional styling
    Show(StyledLine),
    /// Line should be suppressed (filtered out)
    Suppress,
}

/// A log line with applied styling
#[derive(Debug, Clone)]
pub struct StyledLine {
    /// Original line
    pub line: LogLine,
    /// Applied style
    pub style: Style,
}

/// Visual style for text
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Style {
    /// Foreground color
    #[serde(default)]
    pub foreground: Color,
    /// Optional background color
    #[serde(default)]
    pub background: Option<Color>,
    /// Bold text
    #[serde(default)]
    pub bold: bool,
    /// Underlined text
    #[serde(default)]
    pub underline: bool,
    /// Italic text
    #[serde(default)]
    pub italic: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            foreground: Color::Default,
            background: None,
            bold: false,
            underline: false,
            italic: false,
        }
    }
}

/// Terminal colors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    /// Default terminal color
    Default,
    /// Black
    Black,
    /// Red
    Red,
    /// Green
    Green,
    /// Yellow
    Yellow,
    /// Blue
    Blue,
    /// Magenta
    Magenta,
    /// Cyan
    Cyan,
    /// White
    White,
    /// Bright black (gray)
    BrightBlack,
    /// Bright red
    BrightRed,
    /// Bright green
    BrightGreen,
    /// Bright yellow
    BrightYellow,
    /// Bright blue
    BrightBlue,
    /// Bright magenta
    BrightMagenta,
    /// Bright cyan
    BrightCyan,
    /// Bright white
    BrightWhite,
}

impl Default for Color {
    fn default() -> Self {
        Self::Default
    }
}

/// Type of regex match
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchType {
    /// Color entire line if pattern matches
    FullLine,
    /// Color only the matching portion
    MatchOnly,
}

impl Default for MatchType {
    fn default() -> Self {
        Self::FullLine
    }
}

/// A coloring rule with regex pattern and style
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorRule {
    /// Regex pattern to match
    #[serde(with = "serde_regex")]
    pub pattern: Regex,
    /// How to apply the match
    #[serde(default)]
    pub match_type: MatchType,
    /// Style to apply
    pub style: Style,
    /// Rule priority (lower = higher priority)
    #[serde(default)]
    pub priority: u32,
}

/// Collection of color rules
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ColorScheme {
    /// Color rules in this scheme
    #[serde(default)]
    pub rules: Vec<ColorRule>,
}

/// Main filter pipeline that applies filters and colors
pub struct FilterPipeline {
    /// Positive filters (show only if matches)
    positive_set: Option<RegexSet>,
    /// Negative filters (suppress if matches)
    negative_set: Option<RegexSet>,
    /// Color scheme to apply
    color_scheme: Arc<ColorScheme>,
}

impl FilterPipeline {
    /// Create a new filter pipeline
    pub fn new(
        positive_patterns: &[String],
        negative_patterns: &[String],
        color_scheme: Arc<ColorScheme>,
    ) -> Result<Self, FilterError> {
        let positive_set = if positive_patterns.is_empty() {
            None
        } else {
            Some(RegexSet::new(positive_patterns)?)
        };

        let negative_set = if negative_patterns.is_empty() {
            None
        } else {
            Some(RegexSet::new(negative_patterns)?)
        };

        Ok(Self {
            positive_set,
            negative_set,
            color_scheme,
        })
    }

    /// Apply filters and colors to a line
    pub fn apply(&self, line: &LogLine) -> FilterResult {
        let content = line.content.as_ref();

        // Check negative filters first (suppress if matches)
        if let Some(ref negative) = self.negative_set {
            if negative.is_match(content) {
                return FilterResult::Suppress;
            }
        }

        // Check positive filters (suppress if no match)
        if let Some(ref positive) = self.positive_set {
            if !positive.is_match(content) {
                return FilterResult::Suppress;
            }
        }

        // Apply color scheme
        let style = self.apply_colors(content);

        FilterResult::Show(StyledLine {
            line: line.clone(),
            style,
        })
    }

    /// Apply color rules to content
    fn apply_colors(&self, content: &str) -> Style {
        // Find first matching rule (rules are sorted by priority)
        for rule in &self.color_scheme.rules {
            if rule.pattern.is_match(content) {
                return rule.style.clone();
            }
        }

        Style::default()
    }
}

// Custom serde module for Regex
mod serde_regex {
    use regex::Regex;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(regex: &Regex, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(regex.as_str())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Regex, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Regex::new(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_core::SourceId;

    fn make_log_line(content: &str) -> LogLine {
        LogLine::new(SourceId::new(), content.to_string())
    }

    #[test]
    fn test_positive_filter_matching() {
        let pipeline = FilterPipeline::new(
            &["ERROR|WARN".to_string()],
            &[],
            Arc::new(ColorScheme::default()),
        )
        .unwrap();

        let error_line = make_log_line("ERROR: failed");
        let info_line = make_log_line("INFO: success");

        assert!(matches!(pipeline.apply(&error_line), FilterResult::Show(_)));
        assert!(matches!(pipeline.apply(&info_line), FilterResult::Suppress));
    }

    #[test]
    fn test_negative_filter_excluding() {
        let pipeline = FilterPipeline::new(
            &[],
            &["DEBUG".to_string()],
            Arc::new(ColorScheme::default()),
        )
        .unwrap();

        let debug_line = make_log_line("DEBUG: trace");
        let info_line = make_log_line("INFO: success");

        assert!(matches!(
            pipeline.apply(&debug_line),
            FilterResult::Suppress
        ));
        assert!(matches!(pipeline.apply(&info_line), FilterResult::Show(_)));
    }

    #[test]
    fn test_filter_priority_negative_first() {
        let pipeline = FilterPipeline::new(
            &["ERROR".to_string()],
            &["Connection reset".to_string()],
            Arc::new(ColorScheme::default()),
        )
        .unwrap();

        // Matches both filters: negative wins
        let line = make_log_line("ERROR: Connection reset");
        assert!(matches!(pipeline.apply(&line), FilterResult::Suppress));
    }

    #[test]
    fn test_color_application() {
        let mut scheme = ColorScheme::default();
        scheme.rules.push(ColorRule {
            pattern: Regex::new("ERROR").unwrap(),
            match_type: MatchType::FullLine,
            style: Style {
                foreground: Color::Red,
                background: None,
                bold: true,
                underline: false,
                italic: false,
            },
            priority: 0,
        });

        let pipeline = FilterPipeline::new(&[], &[], Arc::new(scheme)).unwrap();

        let line = make_log_line("ERROR: failed");
        if let FilterResult::Show(styled) = pipeline.apply(&line) {
            assert_eq!(styled.style.foreground, Color::Red);
            assert!(styled.style.bold);
        } else {
            panic!("Expected Show result");
        }
    }

    #[test]
    fn test_no_filters_shows_all() {
        let pipeline =
            FilterPipeline::new(&[], &[], Arc::new(ColorScheme::default())).unwrap();

        let line = make_log_line("Any content");
        assert!(matches!(pipeline.apply(&line), FilterResult::Show(_)));
    }

    #[test]
    fn test_multiple_positive_filters() {
        let pipeline = FilterPipeline::new(
            &["ERROR".to_string(), "WARN".to_string()],
            &[],
            Arc::new(ColorScheme::default()),
        )
        .unwrap();

        let error_line = make_log_line("ERROR: bad");
        let warn_line = make_log_line("WARN: suspicious");
        let info_line = make_log_line("INFO: good");

        assert!(matches!(pipeline.apply(&error_line), FilterResult::Show(_)));
        assert!(matches!(pipeline.apply(&warn_line), FilterResult::Show(_)));
        assert!(matches!(pipeline.apply(&info_line), FilterResult::Suppress));
    }

    #[test]
    fn test_multiple_color_rules_priority() {
        let mut scheme = ColorScheme::default();

        // Lower priority (applied last)
        scheme.rules.push(ColorRule {
            pattern: Regex::new("ERROR").unwrap(),
            match_type: MatchType::FullLine,
            style: Style {
                foreground: Color::Red,
                bold: true,
                ..Default::default()
            },
            priority: 1,
        });

        // Higher priority (applied first)
        scheme.rules.push(ColorRule {
            pattern: Regex::new("CRITICAL").unwrap(),
            match_type: MatchType::FullLine,
            style: Style {
                foreground: Color::BrightRed,
                bold: true,
                underline: true,
                ..Default::default()
            },
            priority: 0,
        });

        // Sort by priority
        scheme.rules.sort_by_key(|r| r.priority);

        let pipeline = FilterPipeline::new(&[], &[], Arc::new(scheme)).unwrap();

        // CRITICAL ERROR should match CRITICAL rule (higher priority)
        let line = make_log_line("CRITICAL ERROR: system down");
        if let FilterResult::Show(styled) = pipeline.apply(&line) {
            assert_eq!(styled.style.foreground, Color::BrightRed);
            assert!(styled.style.underline);
        } else {
            panic!("Expected Show result");
        }
    }

    #[test]
    fn test_invalid_regex_error() {
        let result = FilterPipeline::new(
            &["[invalid regex(".to_string()],
            &[],
            Arc::new(ColorScheme::default()),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_style_default() {
        let style = Style::default();
        assert_eq!(style.foreground, Color::Default);
        assert_eq!(style.background, None);
        assert!(!style.bold);
        assert!(!style.underline);
        assert!(!style.italic);
    }

    #[test]
    fn test_color_enum() {
        assert_eq!(Color::default(), Color::Default);
        assert_ne!(Color::Red, Color::Green);
    }

    #[test]
    fn test_match_type_default() {
        assert_eq!(MatchType::default(), MatchType::FullLine);
    }
}
