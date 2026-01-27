//! # Predefined Color Schemes
//!
//! This module provides 50+ built-in color schemes for common log formats.

use crate::{ColorScheme, FilterError};
use serde::Deserialize;
use std::collections::HashMap;

/// Container for all color schemes
#[derive(Debug, Deserialize)]
struct SchemeCollection {
    schemes: HashMap<String, ColorScheme>,
}

/// Load all predefined color schemes from embedded TOML
pub fn load_predefined_schemes() -> Result<HashMap<String, ColorScheme>, FilterError> {
    const SCHEMES_TOML: &str = include_str!("schemes/built-in.toml");

    let collection: SchemeCollection = toml::from_str(SCHEMES_TOML)
        .map_err(|e| FilterError::InvalidRegex(regex::Error::Syntax(e.to_string())))?;

    Ok(collection.schemes)
}

/// Get a specific scheme by name
pub fn get_scheme(name: &str) -> Result<ColorScheme, FilterError> {
    let schemes = load_predefined_schemes()?;
    schemes
        .get(name)
        .cloned()
        .ok_or_else(|| FilterError::InvalidRegex(regex::Error::Syntax(format!("Scheme '{}' not found", name))))
}

/// List all available scheme names
pub fn list_schemes() -> Result<Vec<String>, FilterError> {
    let schemes = load_predefined_schemes()?;
    let mut names: Vec<String> = schemes.keys().cloned().collect();
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_predefined_schemes() {
        let schemes = load_predefined_schemes().unwrap();

        // Should have 40+ schemes
        assert!(
            schemes.len() >= 40,
            "Expected at least 40 schemes, got {}",
            schemes.len()
        );

        // Test a few key ones exist
        assert!(schemes.contains_key("syslog"));
        assert!(schemes.contains_key("apache_access"));
        assert!(schemes.contains_key("nginx_access"));
        assert!(schemes.contains_key("docker"));
        assert!(schemes.contains_key("kubernetes"));
        assert!(schemes.contains_key("json"));
        assert!(schemes.contains_key("python"));
        assert!(schemes.contains_key("java"));
        assert!(schemes.contains_key("nodejs"));
    }

    #[test]
    fn test_get_scheme_syslog() {
        let scheme = get_scheme("syslog").unwrap();

        // Syslog should have multiple rules
        assert!(!scheme.rules.is_empty());

        // Should have rules for different log levels
        let patterns: Vec<String> = scheme.rules.iter().map(|r| r.pattern.as_str().to_string()).collect();
        assert!(patterns.iter().any(|p| p.contains("ERROR")));
        assert!(patterns.iter().any(|p| p.contains("WARN")));
    }

    #[test]
    fn test_get_scheme_not_found() {
        let result = get_scheme("nonexistent_scheme");
        assert!(result.is_err());
    }

    #[test]
    fn test_list_schemes() {
        let names = list_schemes().unwrap();

        // Should be alphabetically sorted
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);

        // Should include key schemes
        assert!(names.contains(&"syslog".to_string()));
        assert!(names.contains(&"docker".to_string()));
        assert!(names.contains(&"json".to_string()));
    }

    #[test]
    fn test_all_schemes_have_rules() {
        let schemes = load_predefined_schemes().unwrap();

        for (name, scheme) in schemes {
            assert!(
                !scheme.rules.is_empty(),
                "Scheme '{}' has no rules",
                name
            );
        }
    }

    #[test]
    fn test_all_schemes_have_valid_regex() {
        let schemes = load_predefined_schemes().unwrap();

        for (name, scheme) in schemes {
            for (idx, rule) in scheme.rules.iter().enumerate() {
                // Regex should be valid (if we got here, serde_regex validated it)
                // Just verify it can be used (doesn't have to match "test")
                let _ = rule.pattern.is_match("test content for validation");
                // If we reach here, the regex is valid
                assert!(
                    !rule.pattern.as_str().is_empty(),
                    "Scheme '{}' rule {} has empty pattern",
                    name,
                    idx
                );
            }
        }
    }

    #[test]
    fn test_scheme_priority_ordering() {
        let scheme = get_scheme("generic_error").unwrap();

        // Rules should be ordered by priority (lower = higher)
        for i in 1..scheme.rules.len() {
            assert!(
                scheme.rules[i - 1].priority <= scheme.rules[i].priority,
                "Rules not properly ordered by priority"
            );
        }
    }

    #[test]
    fn test_parse_color_scheme_from_toml() {
        let toml = r#"
        [schemes.test_scheme]
        rules = [
            { pattern = "ERROR", match_type = "full_line", style = { foreground = "red", bold = true }, priority = 0 }
        ]
        "#;

        let collection: SchemeCollection = toml::from_str(toml).unwrap();
        let test_scheme = &collection.schemes["test_scheme"];

        assert_eq!(test_scheme.rules.len(), 1);
        assert_eq!(test_scheme.rules[0].style.foreground, crate::Color::Red);
        assert!(test_scheme.rules[0].style.bold);
    }

    #[test]
    fn test_scheme_categories() {
        let schemes = load_predefined_schemes().unwrap();

        // System logs
        assert!(schemes.contains_key("syslog"));
        assert!(schemes.contains_key("kern"));
        assert!(schemes.contains_key("auth"));

        // Web servers
        assert!(schemes.contains_key("apache_access"));
        assert!(schemes.contains_key("nginx_access"));

        // Databases
        assert!(schemes.contains_key("mysql"));
        assert!(schemes.contains_key("postgresql"));

        // Containers
        assert!(schemes.contains_key("docker"));
        assert!(schemes.contains_key("kubernetes"));

        // Programming languages
        assert!(schemes.contains_key("python"));
        assert!(schemes.contains_key("java"));
        assert!(schemes.contains_key("nodejs"));

        // Cloud providers
        assert!(schemes.contains_key("aws_cloudtrail"));
        assert!(schemes.contains_key("gcp"));
        assert!(schemes.contains_key("azure"));

        // Structured formats
        assert!(schemes.contains_key("json"));
        assert!(schemes.contains_key("logfmt"));
    }
}
