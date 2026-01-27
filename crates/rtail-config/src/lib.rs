//! # rtail-config
//!
//! Configuration parsing (TOML + legacy multitail.conf).

#![warn(clippy::all)]

use rtail_core::SourceType;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during configuration parsing
#[derive(Debug, Error)]
pub enum ConfigError {
    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// TOML parsing error
    #[error("TOML parse error: {0}")]
    TomlParse(#[from] toml::de::Error),

    /// Validation error
    #[error("Validation error: {0}")]
    Validation(String),
}

/// Global configuration settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    /// Maximum number of lines to buffer per source
    #[serde(default = "default_buffer_lines")]
    pub buffer_lines: usize,

    /// Maximum bytes to buffer per source
    #[serde(default = "default_buffer_bytes")]
    pub buffer_bytes: usize,

    /// Status line position
    #[serde(default = "default_status_line")]
    pub status_line: StatusLinePosition,

    /// Default color scheme
    #[serde(default)]
    pub color_scheme: Option<String>,
}

fn default_buffer_lines() -> usize {
    10000
}

fn default_buffer_bytes() -> usize {
    10 * 1024 * 1024 // 10MB
}

fn default_status_line() -> StatusLinePosition {
    StatusLinePosition::Bottom
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            buffer_lines: default_buffer_lines(),
            buffer_bytes: default_buffer_bytes(),
            status_line: default_status_line(),
            color_scheme: None,
        }
    }
}

/// Status line position
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusLinePosition {
    /// Top of screen
    Top,
    /// Bottom of screen
    Bottom,
    /// Hidden
    None,
}

/// Source configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SourceConfig {
    /// File source
    File {
        /// Path to file
        path: PathBuf,
        /// Follow filename (handle rotation)
        #[serde(default = "default_true")]
        follow: bool,
        /// Start from beginning
        #[serde(default)]
        from_beginning: bool,
        /// Color scheme override
        #[serde(default)]
        color_scheme: Option<String>,
    },
    /// Command execution
    Command {
        /// Command to execute
        command: String,
        /// Color scheme override
        #[serde(default)]
        color_scheme: Option<String>,
    },
    /// Syslog server
    Syslog {
        /// Protocol (tcp/udp)
        protocol: String,
        /// Address to bind
        address: String,
        /// Color scheme override
        #[serde(default)]
        color_scheme: Option<String>,
    },
}

fn default_true() -> bool {
    true
}

impl SourceConfig {
    /// Validate this source configuration
    pub fn validate(&self) -> Result<(), ConfigError> {
        match self {
            SourceConfig::File { path, .. } => {
                if path.as_os_str().is_empty() {
                    return Err(ConfigError::Validation("File path cannot be empty".into()));
                }
                Ok(())
            }
            SourceConfig::Command { command, .. } => {
                if command.is_empty() {
                    return Err(ConfigError::Validation("Command cannot be empty".into()));
                }
                Ok(())
            }
            SourceConfig::Syslog {
                protocol, address, ..
            } => {
                if !matches!(protocol.to_lowercase().as_str(), "tcp" | "udp") {
                    return Err(ConfigError::Validation(format!(
                        "Invalid protocol: {}. Must be 'tcp' or 'udp'",
                        protocol
                    )));
                }
                if address.is_empty() {
                    return Err(ConfigError::Validation("Address cannot be empty".into()));
                }
                Ok(())
            }
        }
    }

    /// Convert to rtail-core SourceType
    pub fn to_source_type(&self) -> SourceType {
        match self {
            SourceConfig::File { path, follow, .. } => SourceType::File {
                path: path.clone(),
                follow: *follow,
            },
            SourceConfig::Command { command, .. } => {
                // Parse command into command + args
                let parts: Vec<String> = command.split_whitespace().map(|s| s.to_string()).collect();
                let (cmd, args) = if parts.is_empty() {
                    (command.clone(), vec![])
                } else {
                    (parts[0].clone(), parts[1..].to_vec())
                };
                SourceType::Command {
                    command: cmd,
                    args,
                }
            }
            SourceConfig::Syslog {
                protocol, address, ..
            } => SourceType::Syslog {
                protocol: match protocol.to_lowercase().as_str() {
                    "tcp" => rtail_core::Protocol::Tcp,
                    "udp" => rtail_core::Protocol::Udp,
                    _ => rtail_core::Protocol::Tcp, // Fallback
                },
                address: address.clone(),
            },
        }
    }
}

/// Complete TOML configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TomlConfig {
    /// Global settings
    #[serde(default)]
    pub global: GlobalConfig,

    /// Sources to tail
    #[serde(default, rename = "source")]
    pub sources: Vec<SourceConfig>,

    /// Positive filters (show only matching lines)
    #[serde(default)]
    pub filters: Vec<String>,

    /// Negative filters (suppress matching lines)
    #[serde(default)]
    pub excludes: Vec<String>,
}

impl TomlConfig {
    /// Parse configuration from TOML string
    pub fn from_str(s: &str) -> Result<Self, ConfigError> {
        let config: TomlConfig = toml::from_str(s)?;
        config.validate()?;
        Ok(config)
    }

    /// Load configuration from file
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path)?;
        Self::from_str(&content)
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<(), ConfigError> {
        // Validate all sources
        for source in &self.sources {
            source.validate()?;
        }

        // Validate buffer limits
        if self.global.buffer_lines == 0 {
            return Err(ConfigError::Validation(
                "buffer_lines must be greater than 0".into(),
            ));
        }
        if self.global.buffer_bytes == 0 {
            return Err(ConfigError::Validation(
                "buffer_bytes must be greater than 0".into(),
            ));
        }

        Ok(())
    }
}

impl Default for TomlConfig {
    fn default() -> Self {
        Self {
            global: GlobalConfig::default(),
            sources: Vec::new(),
            filters: Vec::new(),
            excludes: Vec::new(),
        }
    }
}

/// Runtime configuration (merged from file and CLI)
#[derive(Debug, Clone)]
pub struct Config {
    /// Global settings
    pub global: GlobalConfig,
    /// Sources to tail
    pub sources: Vec<SourceConfig>,
    /// Positive filters
    pub filters: Vec<String>,
    /// Negative filters
    pub excludes: Vec<String>,
}

impl Config {
    /// Create config from TOML config
    pub fn from_toml(toml: TomlConfig) -> Self {
        Self {
            global: toml.global,
            sources: toml.sources,
            filters: toml.filters,
            excludes: toml.excludes,
        }
    }

    /// Merge CLI arguments into config
    pub fn merge_cli_args(mut self, args: CliArgs) -> Self {
        // CLI args override config file
        if let Some(buffer_lines) = args.buffer_lines {
            self.global.buffer_lines = buffer_lines;
        }
        if let Some(color_scheme) = args.color_scheme {
            self.global.color_scheme = Some(color_scheme);
        }

        // Append CLI filters
        self.filters.extend(args.filters);
        self.excludes.extend(args.excludes);

        // Add CLI sources
        for path in args.files {
            self.sources.push(SourceConfig::File {
                path,
                follow: args.follow,
                from_beginning: args.from_beginning,
                color_scheme: None,
            });
        }

        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            global: GlobalConfig::default(),
            sources: Vec::new(),
            filters: Vec::new(),
            excludes: Vec::new(),
        }
    }
}

/// CLI arguments (simplified for Phase 2)
#[derive(Debug, Clone, Default)]
pub struct CliArgs {
    /// Files to tail
    pub files: Vec<PathBuf>,
    /// Buffer lines override
    pub buffer_lines: Option<usize>,
    /// Color scheme override
    pub color_scheme: Option<String>,
    /// Follow filename (not descriptor)
    pub follow: bool,
    /// Start from beginning
    pub from_beginning: bool,
    /// Positive filters
    pub filters: Vec<String>,
    /// Negative filters
    pub excludes: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_toml_config() {
        let toml = r#"
            [global]
            buffer_lines = 5000
            status_line = "bottom"

            [[source]]
            type = "file"
            path = "/var/log/syslog"
            follow = true

            [[source]]
            type = "command"
            command = "docker logs -f myapp"
        "#;

        let config = TomlConfig::from_str(toml).unwrap();

        assert_eq!(config.global.buffer_lines, 5000);
        assert_eq!(config.global.status_line, StatusLinePosition::Bottom);
        assert_eq!(config.sources.len(), 2);
    }

    #[test]
    fn test_config_validation_missing_path() {
        let toml = r#"
            [[source]]
            type = "file"
            path = ""
        "#;

        let result = TomlConfig::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_validation_invalid_protocol() {
        let toml = r#"
            [[source]]
            type = "syslog"
            protocol = "http"
            address = "0.0.0.0:514"
        "#;

        let result = TomlConfig::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_validation_zero_buffer() {
        let toml = r#"
            [global]
            buffer_lines = 0
        "#;

        let result = TomlConfig::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_precedence_cli_over_file() {
        let file_config = Config {
            global: GlobalConfig {
                buffer_lines: 1000,
                ..Default::default()
            },
            ..Default::default()
        };

        let cli_args = CliArgs {
            buffer_lines: Some(5000),
            ..Default::default()
        };

        let merged = file_config.merge_cli_args(cli_args);
        assert_eq!(merged.global.buffer_lines, 5000); // CLI wins
    }

    #[test]
    fn test_default_config() {
        let config = TomlConfig::default();
        assert_eq!(config.global.buffer_lines, 10000);
        assert_eq!(config.global.buffer_bytes, 10 * 1024 * 1024);
        assert_eq!(config.global.status_line, StatusLinePosition::Bottom);
        assert!(config.sources.is_empty());
    }

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
            [[source]]
            type = "file"
            path = "/var/log/test.log"
        "#;

        let config = TomlConfig::from_str(toml).unwrap();
        assert_eq!(config.sources.len(), 1);
        match &config.sources[0] {
            SourceConfig::File {
                path,
                follow,
                from_beginning,
                ..
            } => {
                assert_eq!(path.to_str().unwrap(), "/var/log/test.log");
                assert!(follow); // Default is true
                assert!(!from_beginning); // Default is false
            }
            _ => panic!("Expected File source"),
        }
    }

    #[test]
    fn test_parse_with_filters() {
        let toml = r#"
            filters = ["ERROR", "WARN"]
            excludes = ["DEBUG"]

            [[source]]
            type = "file"
            path = "/var/log/app.log"
        "#;

        let config = TomlConfig::from_str(toml).unwrap();
        assert_eq!(config.filters.len(), 2);
        assert_eq!(config.filters[0], "ERROR");
        assert_eq!(config.excludes.len(), 1);
        assert_eq!(config.excludes[0], "DEBUG");
    }

    #[test]
    fn test_cli_args_merge() {
        let base_config = Config::default();

        let cli_args = CliArgs {
            files: vec![PathBuf::from("/tmp/test.log")],
            buffer_lines: Some(2000),
            filters: vec!["ERROR".to_string()],
            follow: true,
            from_beginning: true,
            ..Default::default()
        };

        let merged = base_config.merge_cli_args(cli_args);

        assert_eq!(merged.global.buffer_lines, 2000);
        assert_eq!(merged.sources.len(), 1);
        assert_eq!(merged.filters.len(), 1);
        assert_eq!(merged.filters[0], "ERROR");
    }

    #[test]
    fn test_source_config_validation() {
        // Valid file source
        let file_source = SourceConfig::File {
            path: PathBuf::from("/var/log/test.log"),
            follow: true,
            from_beginning: false,
            color_scheme: None,
        };
        assert!(file_source.validate().is_ok());

        // Invalid file source (empty path)
        let invalid_file = SourceConfig::File {
            path: PathBuf::from(""),
            follow: true,
            from_beginning: false,
            color_scheme: None,
        };
        assert!(invalid_file.validate().is_err());

        // Valid command source
        let cmd_source = SourceConfig::Command {
            command: "docker logs -f app".to_string(),
            color_scheme: None,
        };
        assert!(cmd_source.validate().is_ok());

        // Invalid command (empty)
        let invalid_cmd = SourceConfig::Command {
            command: "".to_string(),
            color_scheme: None,
        };
        assert!(invalid_cmd.validate().is_err());

        // Valid syslog source
        let syslog_source = SourceConfig::Syslog {
            protocol: "udp".to_string(),
            address: "0.0.0.0:514".to_string(),
            color_scheme: None,
        };
        assert!(syslog_source.validate().is_ok());

        // Invalid syslog (bad protocol)
        let invalid_syslog = SourceConfig::Syslog {
            protocol: "http".to_string(),
            address: "0.0.0.0:514".to_string(),
            color_scheme: None,
        };
        assert!(invalid_syslog.validate().is_err());
    }

    #[test]
    fn test_source_config_to_source_type() {
        // File source
        let file_source = SourceConfig::File {
            path: PathBuf::from("/var/log/test.log"),
            follow: true,
            from_beginning: false,
            color_scheme: None,
        };
        let source_type = file_source.to_source_type();
        assert!(matches!(source_type, SourceType::File { .. }));

        // Command source
        let cmd_source = SourceConfig::Command {
            command: "docker logs -f myapp".to_string(),
            color_scheme: None,
        };
        let source_type = cmd_source.to_source_type();
        if let SourceType::Command { command, args } = source_type {
            assert_eq!(command, "docker");
            assert_eq!(args, vec!["logs", "-f", "myapp"]);
        } else {
            panic!("Expected Command source type");
        }

        // Syslog source
        let syslog_source = SourceConfig::Syslog {
            protocol: "tcp".to_string(),
            address: "0.0.0.0:514".to_string(),
            color_scheme: None,
        };
        let source_type = syslog_source.to_source_type();
        if let SourceType::Syslog { protocol, address } = source_type {
            assert_eq!(protocol, rtail_core::Protocol::Tcp);
            assert_eq!(address, "0.0.0.0:514");
        } else {
            panic!("Expected Syslog source type");
        }
    }

    #[test]
    fn test_status_line_position_serde() {
        // Test in context of global config
        let toml = r#"
            [global]
            status_line = "top"
        "#;
        let config: TomlConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.global.status_line, StatusLinePosition::Top);

        let toml = r#"
            [global]
            status_line = "bottom"
        "#;
        let config: TomlConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.global.status_line, StatusLinePosition::Bottom);

        let toml = r#"
            [global]
            status_line = "none"
        "#;
        let config: TomlConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.global.status_line, StatusLinePosition::None);
    }

    #[test]
    fn test_config_with_color_schemes() {
        let toml = r#"
            [global]
            color_scheme = "syslog"

            [[source]]
            type = "file"
            path = "/var/log/app.log"
            color_scheme = "python"
        "#;

        let config = TomlConfig::from_str(toml).unwrap();
        assert_eq!(config.global.color_scheme, Some("syslog".to_string()));

        if let SourceConfig::File { color_scheme, .. } = &config.sources[0] {
            assert_eq!(color_scheme, &Some("python".to_string()));
        } else {
            panic!("Expected File source");
        }
    }
}
