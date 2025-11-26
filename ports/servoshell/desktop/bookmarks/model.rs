/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Bookmark data models

use serde::{Deserialize, Serialize};
use std::time::SystemTime;
use uuid::Uuid;

/// Transport type for URLs - determines visual indicators
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    /// Standard TCP/IP connection (HTTP/HTTPS)
    Tcp,
    /// Unix Domain Socket (local IPC)
    Unix,
    /// QUIC protocol
    Quic,
    /// Unknown or undetected transport
    Unknown,
}

impl Transport {
    /// Detect transport type from URL string
    pub fn from_url(url: &str) -> Self {
        if url.contains("::unix") {
            Transport::Unix
        } else if url.contains("::tcp") {
            Transport::Tcp
        } else if url.contains("::quic") {
            Transport::Quic
        } else if url.starts_with("http://") || url.starts_with("https://") {
            Transport::Tcp
        } else {
            Transport::Unknown
        }
    }

    /// Get display icon for transport
    pub fn icon(&self) -> &'static str {
        match self {
            Transport::Tcp => "🌐",
            Transport::Unix => "🔌",
            Transport::Quic => "⚡",
            Transport::Unknown => "📄",
        }
    }

    /// Get display name for transport
    pub fn name(&self) -> &'static str {
        match self {
            Transport::Tcp => "TCP",
            Transport::Unix => "UDS",
            Transport::Quic => "QUIC",
            Transport::Unknown => "",
        }
    }
}

impl Default for Transport {
    fn default() -> Self {
        Transport::Unknown
    }
}

/// Special folder types that have fixed purposes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialFolder {
    /// Bookmarks bar (shown below URL bar)
    BookmarksBar,
    /// Other bookmarks (default location)
    OtherBookmarks,
}

/// A single bookmark entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    /// Unique identifier
    pub id: Uuid,

    /// Display name
    pub name: String,

    /// Full URL (including transport prefix like http::unix///)
    pub url: String,

    /// Detected transport type
    pub transport: Transport,

    /// Optional favicon data (base64 encoded PNG)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favicon: Option<String>,

    /// Parent folder ID (None = root/Other Bookmarks)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,

    /// Position within parent folder (for ordering)
    pub position: u32,

    /// Tags for searching/filtering
    #[serde(default)]
    pub tags: Vec<String>,

    /// Creation timestamp (Unix epoch seconds)
    pub created_at: u64,

    /// Last visited timestamp (Unix epoch seconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_visited: Option<u64>,

    /// Visit count
    #[serde(default)]
    pub visit_count: u32,
}

impl Bookmark {
    /// Create a new bookmark with the given name and URL
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Self {
        let url = url.into();
        let transport = Transport::from_url(&url);
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            url,
            transport,
            favicon: None,
            parent_id: None,
            position: 0,
            tags: Vec::new(),
            created_at: now,
            last_visited: None,
            visit_count: 0,
        }
    }

    /// Create a bookmark with a specific parent folder
    pub fn with_parent(mut self, parent_id: Uuid) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    /// Set the position within the folder
    pub fn with_position(mut self, position: u32) -> Self {
        self.position = position;
        self
    }

    /// Add tags to the bookmark
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    /// Record a visit to this bookmark
    pub fn record_visit(&mut self) {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.last_visited = Some(now);
        self.visit_count += 1;
    }

    /// Check if the bookmark matches a search query
    pub fn matches_search(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        self.name.to_lowercase().contains(&query)
            || self.url.to_lowercase().contains(&query)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&query))
    }

    /// Get a display-friendly shortened URL
    pub fn display_url(&self) -> &str {
        // Remove protocol prefix for display
        self.url
            .strip_prefix("https://")
            .or_else(|| self.url.strip_prefix("http://"))
            .or_else(|| self.url.strip_prefix("http::unix///"))
            .or_else(|| self.url.strip_prefix("http::unix//"))
            .unwrap_or(&self.url)
    }
}

/// A bookmark folder for organizing bookmarks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkFolder {
    /// Unique identifier
    pub id: Uuid,

    /// Folder name
    pub name: String,

    /// Parent folder ID (None = root level)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,

    /// Position within parent folder
    pub position: u32,

    /// Whether folder is expanded in tree view
    #[serde(default = "default_expanded")]
    pub is_expanded: bool,

    /// Creation timestamp
    pub created_at: u64,

    /// Optional special folder type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special: Option<SpecialFolder>,
}

fn default_expanded() -> bool {
    true
}

impl BookmarkFolder {
    /// Create a new folder with the given name
    pub fn new(name: impl Into<String>) -> Self {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            parent_id: None,
            position: 0,
            is_expanded: true,
            created_at: now,
            special: None,
        }
    }

    /// Create a special folder
    pub fn special(special_type: SpecialFolder) -> Self {
        let name = match special_type {
            SpecialFolder::BookmarksBar => "Bookmarks Bar",
            SpecialFolder::OtherBookmarks => "Other Bookmarks",
        };

        let mut folder = Self::new(name);
        folder.special = Some(special_type);
        folder
    }

    /// Set parent folder
    pub fn with_parent(mut self, parent_id: Uuid) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    /// Set position
    pub fn with_position(mut self, position: u32) -> Self {
        self.position = position;
        self
    }
}

/// An entry in a bookmark listing (either bookmark or folder)
#[derive(Debug, Clone)]
pub enum BookmarkEntry {
    Bookmark(Bookmark),
    Folder(BookmarkFolder),
}

impl BookmarkEntry {
    /// Get the position for sorting
    pub fn position(&self) -> u32 {
        match self {
            BookmarkEntry::Bookmark(b) => b.position,
            BookmarkEntry::Folder(f) => f.position,
        }
    }

    /// Get the name for display
    pub fn name(&self) -> &str {
        match self {
            BookmarkEntry::Bookmark(b) => &b.name,
            BookmarkEntry::Folder(f) => &f.name,
        }
    }

    /// Check if this is a folder
    pub fn is_folder(&self) -> bool {
        matches!(self, BookmarkEntry::Folder(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transport_detection() {
        assert_eq!(Transport::from_url("https://google.com"), Transport::Tcp);
        assert_eq!(Transport::from_url("http://localhost"), Transport::Tcp);
        assert_eq!(
            Transport::from_url("http::unix///tmp/socket.sock/"),
            Transport::Unix
        );
        assert_eq!(
            Transport::from_url("http::tcp//localhost:8080"),
            Transport::Tcp
        );
        assert_eq!(Transport::from_url("file:///home/test"), Transport::Unknown);
    }

    #[test]
    fn test_bookmark_creation() {
        let bookmark = Bookmark::new("Test", "https://example.com");
        assert_eq!(bookmark.name, "Test");
        assert_eq!(bookmark.url, "https://example.com");
        assert_eq!(bookmark.transport, Transport::Tcp);
        assert_eq!(bookmark.visit_count, 0);
    }

    #[test]
    fn test_bookmark_search() {
        let bookmark = Bookmark::new("My Local Server", "http::unix///tmp/server.sock/")
            .with_tags(vec!["development".to_string(), "local".to_string()]);

        assert!(bookmark.matches_search("local"));
        assert!(bookmark.matches_search("server"));
        assert!(bookmark.matches_search("development"));
        assert!(!bookmark.matches_search("production"));
    }

    #[test]
    fn test_folder_creation() {
        let folder = BookmarkFolder::new("Development");
        assert_eq!(folder.name, "Development");
        assert!(folder.is_expanded);
        assert!(folder.special.is_none());
    }

    #[test]
    fn test_special_folder() {
        let bar = BookmarkFolder::special(SpecialFolder::BookmarksBar);
        assert_eq!(bar.name, "Bookmarks Bar");
        assert_eq!(bar.special, Some(SpecialFolder::BookmarksBar));
    }
}
