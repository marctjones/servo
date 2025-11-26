/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Bookmark management system for ServoIPC browser
//!
//! Provides bookmark storage, organization into folders, and persistence.

mod components;
mod model;
mod store;

pub use components::{
    AddBookmarkDialog, BookmarkStar, BookmarkStarEvent, BookmarksBar, BookmarksBarEvent,
    BookmarksSidebar, SidebarEvent,
};
pub use model::{Bookmark, BookmarkEntry, BookmarkFolder, SpecialFolder, Transport};
pub use store::{BookmarkError, BookmarkStore};
