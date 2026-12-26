/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! URL filtering for domain allowlist/blocklist
//!
//! This module provides URL filtering capabilities for ServoIPC to restrict
//! browsing to specific domains (allowlist) or block specific domains (blocklist).

use serde::{Deserialize, Serialize};
use servo::servo_url::ServoUrl;

/// Result of URL filter check
#[derive(Debug, Clone, PartialEq)]
pub enum FilterResult {
    /// URL is allowed to load
    Allow,
    /// URL is blocked with specified action
    Blocked(BlockAction),
}

/// Action to take when a URL is blocked
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockAction {
    /// Open the URL in the system's default browser
    SystemBrowser,
    /// Block the navigation entirely
    Block,
    /// Show a warning but allow navigation
    Warn,
}

/// Filter mode: allowlist or blocklist
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterMode {
    /// Only allow URLs matching patterns
    Allowlist,
    /// Block URLs matching patterns
    Blocklist,
}

/// Configuration for URL filtering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UrlFilterConfig {
    /// Whether filtering is enabled
    pub enabled: bool,
    /// Filter mode (allowlist or blocklist)
    pub mode: FilterMode,
    /// URL patterns to match (supports glob syntax: *, ?)
    pub patterns: Vec<String>,
    /// Action to take on blocked URLs
    pub on_blocked: BlockAction,
    /// Whether to show warning dialogs
    #[serde(default)]
    pub show_warning: bool,
}

impl Default for UrlFilterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: FilterMode::Allowlist,
            patterns: vec![],
            on_blocked: BlockAction::SystemBrowser,
            show_warning: false,
        }
    }
}

/// URL filter with pattern matching
pub struct UrlFilter {
    enabled: bool,
    mode: FilterMode,
    patterns: Vec<GlobPattern>,
    on_blocked: BlockAction,
    show_warning: bool,
}

/// Simple glob pattern matcher (supports * and ?)
#[derive(Debug, Clone)]
struct GlobPattern {
    pattern: String,
}

impl GlobPattern {
    fn new(pattern: &str) -> Self {
        Self {
            pattern: pattern.to_lowercase(),
        }
    }

    /// Match the pattern against a string
    fn matches(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.matches_recursive(&self.pattern, &text)
    }

    fn matches_recursive(&self, pattern: &str, text: &str) -> bool {
        let mut pattern_chars = pattern.chars().peekable();
        let mut text_chars = text.chars().peekable();

        while let Some(p) = pattern_chars.next() {
            match p {
                '*' => {
                    // * matches zero or more characters
                    let remaining_pattern: String = pattern_chars.collect();
                    if remaining_pattern.is_empty() {
                        return true;
                    }
                    // Try matching * with 0, 1, 2, ... characters
                    let remaining_text: String = text_chars.collect();
                    for i in 0..=remaining_text.len() {
                        if self.matches_recursive(&remaining_pattern, &remaining_text[i..]) {
                            return true;
                        }
                    }
                    return false;
                },
                '?' => {
                    // ? matches exactly one character
                    if text_chars.next().is_none() {
                        return false;
                    }
                },
                c => {
                    // Regular character must match exactly
                    match text_chars.next() {
                        Some(t) if t == c => {},
                        _ => return false,
                    }
                },
            }
        }

        // Pattern is exhausted, text must also be exhausted
        text_chars.next().is_none()
    }
}

impl UrlFilter {
    /// Create a new URL filter from configuration
    pub fn new(config: &UrlFilterConfig) -> Self {
        let patterns = config
            .patterns
            .iter()
            .map(|p| GlobPattern::new(p))
            .collect();

        Self {
            enabled: config.enabled,
            mode: config.mode,
            patterns,
            on_blocked: config.on_blocked,
            show_warning: config.show_warning,
        }
    }

    /// Check if a URL should be allowed
    pub fn check(&self, url: &ServoUrl) -> FilterResult {
        if !self.enabled {
            return FilterResult::Allow;
        }

        // Internal URLs are always allowed
        match url.scheme() {
            "data" | "blob" | "about" | "servo" | "resource" | "javascript" => {
                return FilterResult::Allow;
            },
            _ => {},
        }

        let host = url.host_str().unwrap_or("");
        let full_url = url.as_str();

        // Check if any pattern matches
        let matches = self
            .patterns
            .iter()
            .any(|pattern| pattern.matches(host) || pattern.matches(full_url));

        match (self.mode, matches) {
            (FilterMode::Allowlist, true) => FilterResult::Allow,
            (FilterMode::Allowlist, false) => FilterResult::Blocked(self.on_blocked),
            (FilterMode::Blocklist, true) => FilterResult::Blocked(self.on_blocked),
            (FilterMode::Blocklist, false) => FilterResult::Allow,
        }
    }

    /// Check if a URL string should be allowed (convenience method)
    pub fn check_str(&self, url: &str) -> FilterResult {
        match ServoUrl::parse(url) {
            Ok(parsed) => self.check(&parsed),
            Err(_) => FilterResult::Allow, // Allow malformed URLs to fail naturally
        }
    }

    /// Whether filtering is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Whether to show warning dialogs
    pub fn show_warning(&self) -> bool {
        self.show_warning
    }

    /// Get the current filter mode
    pub fn mode(&self) -> FilterMode {
        self.mode
    }

    /// Get the number of patterns
    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }

    /// Get human-readable description of the filter
    pub fn description(&self) -> String {
        if !self.enabled {
            return "URL filtering disabled".to_string();
        }

        let mode_str = match self.mode {
            FilterMode::Allowlist => "Allowlist",
            FilterMode::Blocklist => "Blocklist",
        };

        format!("{} mode with {} patterns", mode_str, self.patterns.len())
    }

    /// Enable or disable filtering
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Add a pattern to the filter
    pub fn add_pattern(&mut self, pattern: &str) {
        self.patterns.push(GlobPattern::new(pattern));
    }

    /// Remove a pattern from the filter
    pub fn remove_pattern(&mut self, index: usize) -> bool {
        if index < self.patterns.len() {
            self.patterns.remove(index);
            true
        } else {
            false
        }
    }

    /// Get all patterns as strings
    pub fn patterns(&self) -> Vec<&str> {
        self.patterns.iter().map(|p| p.pattern.as_str()).collect()
    }
}

impl Default for UrlFilter {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: FilterMode::Allowlist,
            patterns: vec![],
            on_blocked: BlockAction::SystemBrowser,
            show_warning: false,
        }
    }
}

/// Handle a blocked URL based on the action
pub fn handle_blocked_url(url: &str, action: BlockAction) -> bool {
    match action {
        BlockAction::SystemBrowser => {
            #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
            {
                if let Err(e) = open::that(url) {
                    log::warn!("Failed to open system browser: {}", e);
                }
            }
            false // Don't allow navigation in ServoIPC
        },
        BlockAction::Block => {
            log::info!("Blocked navigation to: {}", url);
            false // Don't allow navigation
        },
        BlockAction::Warn => {
            log::warn!("Warning: navigating to filtered URL: {}", url);
            true // Allow navigation with warning
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> UrlFilterConfig {
        UrlFilterConfig {
            enabled: true,
            mode: FilterMode::Allowlist,
            patterns: vec![
                "*.github.com".to_string(),
                "github.io".to_string(),
                "*.atlassian.net".to_string(),
            ],
            on_blocked: BlockAction::SystemBrowser,
            show_warning: false,
        }
    }

    #[test]
    fn test_glob_pattern_exact() {
        let pattern = GlobPattern::new("example.com");
        assert!(pattern.matches("example.com"));
        assert!(!pattern.matches("www.example.com"));
        assert!(!pattern.matches("example.com.evil.com"));
    }

    #[test]
    fn test_glob_pattern_wildcard() {
        let pattern = GlobPattern::new("*.example.com");
        assert!(pattern.matches("www.example.com"));
        assert!(pattern.matches("api.example.com"));
        assert!(pattern.matches("a.b.example.com"));
        assert!(!pattern.matches("example.com"));
    }

    #[test]
    fn test_glob_pattern_question_mark() {
        let pattern = GlobPattern::new("test?.com");
        assert!(pattern.matches("test1.com"));
        assert!(pattern.matches("testa.com"));
        assert!(!pattern.matches("test.com"));
        assert!(!pattern.matches("test12.com"));
    }

    #[test]
    fn test_allowlist_match() {
        let filter = UrlFilter::new(&create_test_config());
        let url = ServoUrl::parse("https://api.github.com/repos").unwrap();
        assert_eq!(filter.check(&url), FilterResult::Allow);
    }

    #[test]
    fn test_allowlist_no_match() {
        let filter = UrlFilter::new(&create_test_config());
        let url = ServoUrl::parse("https://example.com/").unwrap();
        assert_eq!(
            filter.check(&url),
            FilterResult::Blocked(BlockAction::SystemBrowser)
        );
    }

    #[test]
    fn test_internal_urls_always_allowed() {
        let filter = UrlFilter::new(&create_test_config());

        let about = ServoUrl::parse("about:blank").unwrap();
        assert_eq!(filter.check(&about), FilterResult::Allow);

        let data = ServoUrl::parse("data:text/html,<h1>test</h1>").unwrap();
        assert_eq!(filter.check(&data), FilterResult::Allow);
    }

    #[test]
    fn test_blocklist_mode() {
        let config = UrlFilterConfig {
            enabled: true,
            mode: FilterMode::Blocklist,
            patterns: vec!["*.ads.com".to_string(), "tracking.*".to_string()],
            on_blocked: BlockAction::Block,
            show_warning: false,
        };

        let filter = UrlFilter::new(&config);

        let allowed = ServoUrl::parse("https://example.com/").unwrap();
        assert_eq!(filter.check(&allowed), FilterResult::Allow);

        let blocked = ServoUrl::parse("https://www.ads.com/banner").unwrap();
        assert_eq!(
            filter.check(&blocked),
            FilterResult::Blocked(BlockAction::Block)
        );

        let blocked2 = ServoUrl::parse("https://tracking.example.com/").unwrap();
        assert_eq!(
            filter.check(&blocked2),
            FilterResult::Blocked(BlockAction::Block)
        );
    }

    #[test]
    fn test_disabled_filter() {
        let mut config = create_test_config();
        config.enabled = false;

        let filter = UrlFilter::new(&config);
        let url = ServoUrl::parse("https://anything.com/").unwrap();
        assert_eq!(filter.check(&url), FilterResult::Allow);
    }

    #[test]
    fn test_case_insensitive() {
        let filter = UrlFilter::new(&create_test_config());

        let url1 = ServoUrl::parse("https://API.GITHUB.COM/repos").unwrap();
        assert_eq!(filter.check(&url1), FilterResult::Allow);

        let url2 = ServoUrl::parse("https://Api.GitHub.Com/repos").unwrap();
        assert_eq!(filter.check(&url2), FilterResult::Allow);
    }

    #[test]
    fn test_add_remove_pattern() {
        let mut filter = UrlFilter::default();
        filter.set_enabled(true);

        assert_eq!(filter.pattern_count(), 0);

        filter.add_pattern("*.test.com");
        assert_eq!(filter.pattern_count(), 1);

        filter.add_pattern("example.org");
        assert_eq!(filter.pattern_count(), 2);

        filter.remove_pattern(0);
        assert_eq!(filter.pattern_count(), 1);
        assert_eq!(filter.patterns(), vec!["example.org"]);
    }

    #[test]
    fn test_description() {
        let filter = UrlFilter::new(&create_test_config());
        assert_eq!(filter.description(), "Allowlist mode with 3 patterns");

        let disabled = UrlFilter::default();
        assert_eq!(disabled.description(), "URL filtering disabled");
    }
}
