/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Bookmark storage and persistence

use super::model::{Bookmark, BookmarkEntry, BookmarkFolder, SpecialFolder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during bookmark operations
#[derive(Error, Debug)]
pub enum BookmarkError {
    #[error("Bookmark not found: {0}")]
    NotFound(Uuid),

    #[error("Folder not found: {0}")]
    FolderNotFound(Uuid),

    #[error("Cannot modify special folder: {0}")]
    CannotModifySpecialFolder(String),

    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid bookmark data: {0}")]
    InvalidData(String),
}

/// Serializable format for bookmark storage
#[derive(Serialize, Deserialize)]
struct BookmarkData {
    version: u32,
    folders: Vec<BookmarkFolder>,
    bookmarks: Vec<Bookmark>,
}

impl Default for BookmarkData {
    fn default() -> Self {
        Self {
            version: 1,
            folders: Vec::new(),
            bookmarks: Vec::new(),
        }
    }
}

/// Bookmark storage and management
pub struct BookmarkStore {
    /// All bookmarks indexed by ID
    bookmarks: HashMap<Uuid, Bookmark>,

    /// All folders indexed by ID
    folders: HashMap<Uuid, BookmarkFolder>,

    /// Bookmarks Bar folder ID
    bookmarks_bar_id: Uuid,

    /// Other Bookmarks folder ID
    other_bookmarks_id: Uuid,

    /// File path for persistence
    storage_path: PathBuf,

    /// Whether store has unsaved changes
    dirty: bool,
}

impl BookmarkStore {
    /// Create or load a bookmark store from the given path
    pub fn load_or_create(storage_path: PathBuf) -> Result<Self, BookmarkError> {
        let mut store = if storage_path.exists() {
            Self::load_from_file(&storage_path)?
        } else {
            Self::create_new(storage_path.clone())
        };

        store.storage_path = storage_path;
        Ok(store)
    }

    /// Create a new empty bookmark store with default folders
    fn create_new(storage_path: PathBuf) -> Self {
        let mut folders = HashMap::new();

        // Create special folders
        let bookmarks_bar = BookmarkFolder::special(SpecialFolder::BookmarksBar);
        let other_bookmarks = BookmarkFolder::special(SpecialFolder::OtherBookmarks);

        let bookmarks_bar_id = bookmarks_bar.id;
        let other_bookmarks_id = other_bookmarks.id;

        folders.insert(bookmarks_bar.id, bookmarks_bar);
        folders.insert(other_bookmarks.id, other_bookmarks);

        Self {
            bookmarks: HashMap::new(),
            folders,
            bookmarks_bar_id,
            other_bookmarks_id,
            storage_path,
            dirty: true,
        }
    }

    /// Load bookmark store from file
    fn load_from_file(path: &PathBuf) -> Result<Self, BookmarkError> {
        let content = fs::read_to_string(path)?;
        let data: BookmarkData = serde_json::from_str(&content)?;

        let mut bookmarks = HashMap::new();
        let mut folders = HashMap::new();

        for folder in data.folders {
            folders.insert(folder.id, folder);
        }

        for bookmark in data.bookmarks {
            bookmarks.insert(bookmark.id, bookmark);
        }

        // Find special folder IDs
        let bookmarks_bar_id = folders
            .values()
            .find(|f| f.special == Some(SpecialFolder::BookmarksBar))
            .map(|f| f.id)
            .unwrap_or_else(|| {
                let folder = BookmarkFolder::special(SpecialFolder::BookmarksBar);
                let id = folder.id;
                folders.insert(id, folder);
                id
            });

        let other_bookmarks_id = folders
            .values()
            .find(|f| f.special == Some(SpecialFolder::OtherBookmarks))
            .map(|f| f.id)
            .unwrap_or_else(|| {
                let folder = BookmarkFolder::special(SpecialFolder::OtherBookmarks);
                let id = folder.id;
                folders.insert(id, folder);
                id
            });

        Ok(Self {
            bookmarks,
            folders,
            bookmarks_bar_id,
            other_bookmarks_id,
            storage_path: path.clone(),
            dirty: false,
        })
    }

    /// Save bookmarks to disk
    pub fn save(&mut self) -> Result<(), BookmarkError> {
        if !self.dirty {
            return Ok(());
        }

        // Ensure parent directory exists
        if let Some(parent) = self.storage_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let data = BookmarkData {
            version: 1,
            folders: self.folders.values().cloned().collect(),
            bookmarks: self.bookmarks.values().cloned().collect(),
        };

        let json = serde_json::to_string_pretty(&data)?;
        fs::write(&self.storage_path, json)?;
        self.dirty = false;

        Ok(())
    }

    /// Get the bookmarks bar folder ID
    pub fn bookmarks_bar_id(&self) -> Uuid {
        self.bookmarks_bar_id
    }

    /// Get the other bookmarks folder ID
    pub fn other_bookmarks_id(&self) -> Uuid {
        self.other_bookmarks_id
    }

    /// Add a new bookmark
    pub fn add_bookmark(&mut self, bookmark: Bookmark) -> Uuid {
        let id = bookmark.id;
        self.bookmarks.insert(id, bookmark);
        self.dirty = true;
        id
    }

    /// Remove a bookmark
    pub fn remove_bookmark(&mut self, id: Uuid) -> Option<Bookmark> {
        self.dirty = true;
        self.bookmarks.remove(&id)
    }

    /// Get a bookmark by ID
    pub fn get_bookmark(&self, id: Uuid) -> Option<&Bookmark> {
        self.bookmarks.get(&id)
    }

    /// Get a mutable bookmark by ID
    pub fn get_bookmark_mut(&mut self, id: Uuid) -> Option<&mut Bookmark> {
        self.dirty = true;
        self.bookmarks.get_mut(&id)
    }

    /// Update a bookmark
    pub fn update_bookmark(&mut self, id: Uuid, bookmark: Bookmark) -> Result<(), BookmarkError> {
        if !self.bookmarks.contains_key(&id) {
            return Err(BookmarkError::NotFound(id));
        }
        self.bookmarks.insert(id, bookmark);
        self.dirty = true;
        Ok(())
    }

    /// Add a new folder
    pub fn add_folder(&mut self, folder: BookmarkFolder) -> Uuid {
        let id = folder.id;
        self.folders.insert(id, folder);
        self.dirty = true;
        id
    }

    /// Remove a folder (and optionally its contents)
    pub fn remove_folder(&mut self, id: Uuid, recursive: bool) -> Result<(), BookmarkError> {
        let folder = self
            .folders
            .get(&id)
            .ok_or(BookmarkError::FolderNotFound(id))?;

        if folder.special.is_some() {
            return Err(BookmarkError::CannotModifySpecialFolder(
                folder.name.clone(),
            ));
        }

        if recursive {
            // Remove all bookmarks in this folder
            let bookmark_ids: Vec<Uuid> = self
                .bookmarks
                .values()
                .filter(|b| b.parent_id == Some(id))
                .map(|b| b.id)
                .collect();

            for bm_id in bookmark_ids {
                self.bookmarks.remove(&bm_id);
            }

            // Remove all subfolders
            let subfolder_ids: Vec<Uuid> = self
                .folders
                .values()
                .filter(|f| f.parent_id == Some(id))
                .map(|f| f.id)
                .collect();

            for folder_id in subfolder_ids {
                self.remove_folder(folder_id, true)?;
            }
        }

        self.folders.remove(&id);
        self.dirty = true;
        Ok(())
    }

    /// Get a folder by ID
    pub fn get_folder(&self, id: Uuid) -> Option<&BookmarkFolder> {
        self.folders.get(&id)
    }

    /// Get a mutable folder by ID
    pub fn get_folder_mut(&mut self, id: Uuid) -> Option<&mut BookmarkFolder> {
        self.dirty = true;
        self.folders.get_mut(&id)
    }

    /// Move bookmark to a different folder
    pub fn move_bookmark(
        &mut self,
        bookmark_id: Uuid,
        folder_id: Option<Uuid>,
    ) -> Result<(), BookmarkError> {
        // Validate folder exists if specified
        if let Some(fid) = folder_id {
            if !self.folders.contains_key(&fid) {
                return Err(BookmarkError::FolderNotFound(fid));
            }
        }

        let bookmark = self
            .bookmarks
            .get_mut(&bookmark_id)
            .ok_or(BookmarkError::NotFound(bookmark_id))?;

        bookmark.parent_id = folder_id;
        self.dirty = true;
        Ok(())
    }

    /// Get contents of a folder (bookmarks and subfolders)
    pub fn get_folder_contents(&self, folder_id: Option<Uuid>) -> Vec<BookmarkEntry> {
        let mut entries: Vec<BookmarkEntry> = Vec::new();

        // Get subfolders
        for folder in self.folders.values() {
            if folder.parent_id == folder_id && folder.special.is_none() {
                entries.push(BookmarkEntry::Folder(folder.clone()));
            }
        }

        // Get bookmarks
        for bookmark in self.bookmarks.values() {
            if bookmark.parent_id == folder_id {
                entries.push(BookmarkEntry::Bookmark(bookmark.clone()));
            }
        }

        // Sort by position
        entries.sort_by_key(|e| e.position());

        entries
    }

    /// Get bookmarks in the bookmarks bar
    pub fn get_bookmarks_bar(&self) -> Vec<BookmarkEntry> {
        self.get_folder_contents(Some(self.bookmarks_bar_id))
    }

    /// Check if a URL is bookmarked
    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.values().any(|b| b.url == url)
    }

    /// Get bookmark by URL
    pub fn get_by_url(&self, url: &str) -> Option<&Bookmark> {
        self.bookmarks.values().find(|b| b.url == url)
    }

    /// Search bookmarks by query
    pub fn search(&self, query: &str) -> Vec<&Bookmark> {
        if query.is_empty() {
            return Vec::new();
        }

        self.bookmarks
            .values()
            .filter(|b| b.matches_search(query))
            .collect()
    }

    /// Get all bookmarks (for export)
    pub fn all_bookmarks(&self) -> Vec<&Bookmark> {
        self.bookmarks.values().collect()
    }

    /// Get all folders (for export)
    pub fn all_folders(&self) -> Vec<&BookmarkFolder> {
        self.folders.values().collect()
    }

    /// Get recently added bookmarks
    pub fn recent_bookmarks(&self, limit: usize) -> Vec<&Bookmark> {
        let mut bookmarks: Vec<&Bookmark> = self.bookmarks.values().collect();
        bookmarks.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        bookmarks.truncate(limit);
        bookmarks
    }

    /// Get most visited bookmarks
    pub fn most_visited(&self, limit: usize) -> Vec<&Bookmark> {
        let mut bookmarks: Vec<&Bookmark> = self.bookmarks.values().collect();
        bookmarks.sort_by(|a, b| b.visit_count.cmp(&a.visit_count));
        bookmarks.truncate(limit);
        bookmarks
    }

    /// Toggle folder expanded state
    pub fn toggle_folder_expanded(&mut self, folder_id: Uuid) {
        if let Some(folder) = self.folders.get_mut(&folder_id) {
            folder.is_expanded = !folder.is_expanded;
            self.dirty = true;
        }
    }

    /// Quick add bookmark to bookmarks bar
    pub fn quick_add_to_bar(&mut self, name: impl Into<String>, url: impl Into<String>) -> Uuid {
        let position = self.get_bookmarks_bar().len() as u32;
        let bookmark = Bookmark::new(name, url)
            .with_parent(self.bookmarks_bar_id)
            .with_position(position);
        self.add_bookmark(bookmark)
    }

    /// Quick add bookmark to other bookmarks
    pub fn quick_add(&mut self, name: impl Into<String>, url: impl Into<String>) -> Uuid {
        let position = self
            .get_folder_contents(Some(self.other_bookmarks_id))
            .len() as u32;
        let bookmark = Bookmark::new(name, url)
            .with_parent(self.other_bookmarks_id)
            .with_position(position);
        self.add_bookmark(bookmark)
    }

    /// Get the default storage path for bookmarks
    pub fn default_storage_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("servo")
            .join("bookmarks.json")
    }
}

impl Drop for BookmarkStore {
    fn drop(&mut self) {
        // Auto-save on drop
        if self.dirty {
            let _ = self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn create_test_store() -> BookmarkStore {
        let dir = tempdir().unwrap();
        let path = dir.path().join("bookmarks.json");
        BookmarkStore::load_or_create(path).unwrap()
    }

    #[test]
    fn test_create_store() {
        let store = create_test_store();
        assert!(store.bookmarks.is_empty());
        assert_eq!(store.folders.len(), 2); // BookmarksBar + OtherBookmarks
    }

    #[test]
    fn test_add_bookmark() {
        let mut store = create_test_store();
        let id = store.quick_add("Test", "https://example.com");

        assert!(store.get_bookmark(id).is_some());
        assert!(store.is_bookmarked("https://example.com"));
    }

    #[test]
    fn test_add_to_bookmarks_bar() {
        let mut store = create_test_store();
        let id = store.quick_add_to_bar("Bar Item", "https://example.com");

        let bar = store.get_bookmarks_bar();
        assert_eq!(bar.len(), 1);

        if let BookmarkEntry::Bookmark(b) = &bar[0] {
            assert_eq!(b.id, id);
        } else {
            panic!("Expected bookmark");
        }
    }

    #[test]
    fn test_remove_bookmark() {
        let mut store = create_test_store();
        let id = store.quick_add("Test", "https://example.com");

        assert!(store.is_bookmarked("https://example.com"));
        store.remove_bookmark(id);
        assert!(!store.is_bookmarked("https://example.com"));
    }

    #[test]
    fn test_search() {
        let mut store = create_test_store();
        store.quick_add("Google", "https://google.com");
        store.quick_add("GitHub", "https://github.com");
        store.quick_add("Local Server", "http::unix///tmp/server.sock/");

        let results = store.search("git");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "GitHub");

        let results = store.search("local");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Local Server");
    }

    #[test]
    fn test_folder_operations() {
        let mut store = create_test_store();

        let folder = BookmarkFolder::new("Development").with_parent(store.bookmarks_bar_id);
        let folder_id = store.add_folder(folder);

        let bookmark =
            Bookmark::new("Local API", "http::unix///tmp/api.sock/").with_parent(folder_id);
        store.add_bookmark(bookmark);

        let contents = store.get_folder_contents(Some(folder_id));
        assert_eq!(contents.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("bookmarks.json");

        // Create and populate store
        {
            let mut store = BookmarkStore::load_or_create(path.clone()).unwrap();
            store.quick_add("Test", "https://example.com");
            store.save().unwrap();
        }

        // Load and verify
        {
            let store = BookmarkStore::load_or_create(path).unwrap();
            assert!(store.is_bookmarked("https://example.com"));
        }
    }
}
