# ServoIPC Browser UI Design - Bookmarks Integration

## Design Goals

1. **Modern, Clean Interface** - Inspired by Arc, Firefox, and Chrome
2. **First-Class Bookmarks** - Easy access, quick add, visual organization
3. **Transport-Aware** - Show UDS/TCP/QUIC transport clearly
4. **Space Efficient** - Maximize web content area
5. **Keyboard Accessible** - Full keyboard navigation

---

## UI Layout Overview

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ ◀ ▶ ↻  │ 🔒 UDS │ http::unix///tmp/socket.sock/page    │ ☆ │ ⋮ │  ─ □ ✕  │
├─────────────────────────────────────────────────────────────────────────────┤
│ ★ Bookmarks  │ 📁 Dev Tools  │ 📁 Apps  │ 📁 Docs                     [+] │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│                                                                             │
│                          Web Content Area                                   │
│                                                                             │
│                                                                             │
│                                                                             │
│                                                                             │
├─────────────────────────────────────────────────────────────────────────────┤
│ Ready                                                              100% ▼  │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Component Breakdown

### 1. Navigation Bar (Top)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ [◀][▶][↻]  │ 🔒 [UDS] │ [________________URL________________] │[☆][⋮]│─□✕│
└─────────────────────────────────────────────────────────────────────────────┘
     │            │              │                                    │   │
     │            │              │                                    │   └─ Window controls
     │            │              │                                    └─ Bookmark star + Menu
     │            │              └─ URL Bar with transport badge
     │            └─ Security indicator (🔒 secure, ⚠ insecure)
     └─ Navigation: Back, Forward, Reload/Stop
```

**New Features:**
- **Bookmark Star (☆/★)** - Click to bookmark, filled when bookmarked
- **Smart URL Display** - Shows transport badge inline
- **Overflow Menu (⋮)** - Downloads, Extensions, Settings

### 2. Bookmarks Bar (Collapsible)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ ★ Quick Launch  │ 📁 Development ▼  │ 📁 Applications ▼  │ + Add Page    │
├─────────────────────────────────────────────────────────────────────────────┤
│                              ▼ Folder Expanded                              │
│ ┌─────────────────────────────────────────────────────────────────────────┐ │
│ │  🌐 GitHub          │  🔧 Local Dev Server  │  📱 Mobile Preview       │ │
│ │  🌐 Docs            │  🔧 API Playground    │  📱 Responsive Test      │ │
│ └─────────────────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Features:**
- **Favicon Display** - Visual identification
- **Folder Dropdowns** - Organize bookmarks
- **Drag & Drop** - Reorder bookmarks
- **Quick Add (+)** - Add current page with one click
- **Transport Icons** - 🌐 TCP, 🔌 UDS, ⚡ QUIC

### 3. Bookmarks Sidebar (Toggle with Ctrl+B)

```
┌────────────────────────┬────────────────────────────────────────────────────┐
│   📚 BOOKMARKS        │                                                    │
│  ─────────────────────│                                                    │
│  🔍 Search...         │                                                    │
│                       │                                                    │
│  ★ Bookmarks Bar      │                                                    │
│    ├─ Quick Launch    │                                                    │
│    ├─ 📁 Development  │                  Web Content                       │
│    │   ├─ Local API   │                                                    │
│    │   ├─ UDS Server  │                                                    │
│    │   └─ Test Page   │                                                    │
│    └─ 📁 Applications │                                                    │
│        ├─ Notes App   │                                                    │
│        └─ Kanboard    │                                                    │
│                       │                                                    │
│  📁 Other Bookmarks   │                                                    │
│    ├─ Documentation   │                                                    │
│    └─ Resources       │                                                    │
│                       │                                                    │
│  🕐 Recently Added    │                                                    │
│    ├─ Page 1 (today)  │                                                    │
│    └─ Page 2 (yday)   │                                                    │
└────────────────────────┴────────────────────────────────────────────────────┘
```

**Features:**
- **Search** - Filter bookmarks by name/URL
- **Tree View** - Hierarchical organization
- **Recent Bookmarks** - Quick access to new adds
- **Context Menu** - Edit, Delete, Open in New Tab
- **Transport Indicators** - Color-coded by connection type

### 4. Add Bookmark Dialog

```
┌─────────────────────────────────────────────────────────────────────────┐
│                        ★ Add Bookmark                               ✕  │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  Name:     [UDS Demo Server - Home Page________________]                │
│                                                                         │
│  URL:      http::unix///tmp/servo-sockets/localhost.sock/               │
│            [UDS] 🔒 Secure local connection                             │
│                                                                         │
│  Folder:   [📁 Development                          ▼]                  │
│            ○ Bookmarks Bar                                              │
│            ● Development                                                │
│            ○ Applications                                               │
│            ○ Other Bookmarks                                            │
│            [+ New Folder...]                                            │
│                                                                         │
│  Tags:     [local, uds, demo___________________________]                │
│                                                                         │
├─────────────────────────────────────────────────────────────────────────┤
│                                    [Cancel]  [Save Bookmark]            │
└─────────────────────────────────────────────────────────────────────────┘
```

### 5. Bookmark Manager (Full Page)

Access via `Ctrl+Shift+B` or Menu → Bookmarks → Manage Bookmarks

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ ◀ ▶ ↻  │ 🔒 │ servo://bookmarks                                    │ ☆ │ ⋮ │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │  📚 Bookmark Manager                              [Import] [Export] │   │
│  ├─────────────────────────────────────────────────────────────────────┤   │
│  │  🔍 [Search bookmarks...________________________________]           │   │
│  ├─────────────────────────────────────────────────────────────────────┤   │
│  │                                                                     │   │
│  │  ┌──────────────┬───────────────────────────────────────────────┐  │   │
│  │  │ FOLDERS      │  BOOKMARKS                                    │  │   │
│  │  ├──────────────┼───────────────────────────────────────────────┤  │   │
│  │  │ ★ Bar        │  Name              URL               Transport│  │   │
│  │  │ 📁 Dev       │  ────────────────────────────────────────────│  │   │
│  │  │ 📁 Apps      │  🔌 Local API      http::unix///...     UDS  │  │   │
│  │  │ 📁 Other     │  🔌 Notes App      http::unix///...     UDS  │  │   │
│  │  │              │  🌐 GitHub         https://github...    TCP  │  │   │
│  │  │              │  🌐 Servo Docs     https://servo...     TCP  │  │   │
│  │  └──────────────┴───────────────────────────────────────────────┘  │   │
│  │                                                                     │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Data Model

### Bookmark Structure

```rust
/// A single bookmark entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    /// Unique identifier
    pub id: Uuid,

    /// Display name
    pub name: String,

    /// Full URL (including transport prefix)
    pub url: String,

    /// Detected transport type
    pub transport: Transport,

    /// Optional favicon data (base64 encoded)
    pub favicon: Option<String>,

    /// Parent folder ID (None = root)
    pub parent_id: Option<Uuid>,

    /// Position within parent folder
    pub position: u32,

    /// Tags for searching/filtering
    pub tags: Vec<String>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last visited timestamp
    pub last_visited: Option<DateTime<Utc>>,

    /// Visit count
    pub visit_count: u32,
}

/// A bookmark folder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkFolder {
    pub id: Uuid,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub position: u32,
    pub is_expanded: bool,
    pub created_at: DateTime<Utc>,
}

/// Special folder types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialFolder {
    BookmarksBar,
    OtherBookmarks,
    RecentlyAdded,
}

/// Transport type for visual indicators
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Transport {
    Tcp,   // 🌐 Standard HTTP/HTTPS
    Unix,  // 🔌 Unix Domain Socket
    Quic,  // ⚡ QUIC protocol
}
```

### Bookmark Store

```rust
/// Bookmark storage and management
pub struct BookmarkStore {
    /// All bookmarks indexed by ID
    bookmarks: HashMap<Uuid, Bookmark>,

    /// All folders indexed by ID
    folders: HashMap<Uuid, BookmarkFolder>,

    /// Special folder IDs
    bookmarks_bar_id: Uuid,
    other_bookmarks_id: Uuid,

    /// File path for persistence
    storage_path: PathBuf,

    /// Whether store has unsaved changes
    dirty: bool,
}

impl BookmarkStore {
    /// Create or load bookmark store
    pub fn load_or_create(storage_path: PathBuf) -> Result<Self, Error>;

    /// Save bookmarks to disk
    pub fn save(&mut self) -> Result<(), Error>;

    /// Add a new bookmark
    pub fn add_bookmark(&mut self, bookmark: Bookmark) -> Uuid;

    /// Remove a bookmark
    pub fn remove_bookmark(&mut self, id: Uuid) -> Option<Bookmark>;

    /// Update a bookmark
    pub fn update_bookmark(&mut self, id: Uuid, bookmark: Bookmark);

    /// Move bookmark to folder
    pub fn move_to_folder(&mut self, bookmark_id: Uuid, folder_id: Option<Uuid>);

    /// Search bookmarks
    pub fn search(&self, query: &str) -> Vec<&Bookmark>;

    /// Get bookmarks in folder
    pub fn get_folder_contents(&self, folder_id: Option<Uuid>) -> Vec<BookmarkEntry>;

    /// Check if URL is bookmarked
    pub fn is_bookmarked(&self, url: &str) -> bool;

    /// Get bookmark by URL
    pub fn get_by_url(&self, url: &str) -> Option<&Bookmark>;
}
```

---

## UI Components (Rust/egui)

### BookmarkStar Component

```rust
/// Star button for quick bookmarking
pub struct BookmarkStar {
    is_bookmarked: bool,
    bookmark_id: Option<Uuid>,
    on_click: Box<dyn FnMut(BookmarkStarEvent)>,
}

pub enum BookmarkStarEvent {
    AddBookmark,
    EditBookmark(Uuid),
    RemoveBookmark(Uuid),
}

impl BookmarkStar {
    pub fn show(&mut self, ui: &mut Ui, theme: &ServoTheme) -> Response {
        let icon = if self.is_bookmarked { "★" } else { "☆" };
        let color = if self.is_bookmarked {
            theme.colors.warning  // Gold star
        } else {
            theme.colors.text_secondary
        };

        let response = ui.add(
            Button::new(RichText::new(icon).size(18.0).color(color))
                .frame(false)
        );

        if response.clicked() {
            if self.is_bookmarked {
                (self.on_click)(BookmarkStarEvent::EditBookmark(self.bookmark_id.unwrap()));
            } else {
                (self.on_click)(BookmarkStarEvent::AddBookmark);
            }
        }

        response
    }
}
```

### BookmarksBar Component

```rust
/// Horizontal bookmarks bar below navigation
pub struct BookmarksBar {
    theme: ServoTheme,
    visible: bool,
    expanded_folder: Option<Uuid>,
}

impl BookmarksBar {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        store: &BookmarkStore,
        on_navigate: &mut Option<String>,
    ) {
        if !self.visible {
            return;
        }

        TopBottomPanel::top("bookmarks_bar")
            .exact_height(32.0)
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    // Get bookmarks bar contents
                    let items = store.get_folder_contents(Some(store.bookmarks_bar_id));

                    for item in items {
                        match item {
                            BookmarkEntry::Bookmark(bm) => {
                                self.show_bookmark_button(ui, &bm, on_navigate);
                            }
                            BookmarkEntry::Folder(folder) => {
                                self.show_folder_dropdown(ui, &folder, store, on_navigate);
                            }
                        }
                    }

                    // Quick add button
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("+ Add").clicked() {
                            // Open add bookmark dialog
                        }
                    });
                });
            });
    }

    fn show_bookmark_button(
        &self,
        ui: &mut Ui,
        bookmark: &Bookmark,
        on_navigate: &mut Option<String>,
    ) {
        let icon = match bookmark.transport {
            Transport::Unix => "🔌",
            Transport::Tcp => "🌐",
            Transport::Quic => "⚡",
        };

        let button = Button::new(
            RichText::new(format!("{} {}", icon, bookmark.name))
                .size(12.0)
        )
        .corner_radius(4.0);

        if ui.add(button).clicked() {
            *on_navigate = Some(bookmark.url.clone());
        }
    }

    fn show_folder_dropdown(
        &mut self,
        ui: &mut Ui,
        folder: &BookmarkFolder,
        store: &BookmarkStore,
        on_navigate: &mut Option<String>,
    ) {
        ui.menu_button(format!("📁 {} ▼", folder.name), |ui| {
            let contents = store.get_folder_contents(Some(folder.id));

            for item in contents {
                if let BookmarkEntry::Bookmark(bm) = item {
                    if ui.button(&bm.name).clicked() {
                        *on_navigate = Some(bm.url.clone());
                        ui.close_menu();
                    }
                }
            }
        });
    }
}
```

### BookmarksSidebar Component

```rust
/// Sidebar panel for bookmark browsing
pub struct BookmarksSidebar {
    theme: ServoTheme,
    visible: bool,
    width: f32,
    search_query: String,
    selected_folder: Option<Uuid>,
}

impl BookmarksSidebar {
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        store: &mut BookmarkStore,
        on_navigate: &mut Option<String>,
    ) {
        if !self.visible {
            return;
        }

        SidePanel::left("bookmarks_sidebar")
            .resizable(true)
            .default_width(self.width)
            .width_range(200.0..=400.0)
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    ui.heading("📚 Bookmarks");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("✕").clicked() {
                            self.visible = false;
                        }
                    });
                });

                ui.separator();

                // Search bar
                ui.horizontal(|ui| {
                    ui.label("🔍");
                    ui.text_edit_singleline(&mut self.search_query);
                });

                ui.separator();

                // Bookmark tree
                ScrollArea::vertical().show(ui, |ui| {
                    self.show_folder_tree(ui, store, None, 0, on_navigate);
                });
            });
    }

    fn show_folder_tree(
        &mut self,
        ui: &mut Ui,
        store: &mut BookmarkStore,
        parent_id: Option<Uuid>,
        depth: usize,
        on_navigate: &mut Option<String>,
    ) {
        let contents = store.get_folder_contents(parent_id);
        let indent = depth as f32 * 16.0;

        for item in contents {
            ui.horizontal(|ui| {
                ui.add_space(indent);

                match item {
                    BookmarkEntry::Folder(folder) => {
                        let icon = if folder.is_expanded { "📂" } else { "📁" };
                        if ui.button(format!("{} {}", icon, folder.name)).clicked() {
                            store.toggle_folder_expanded(folder.id);
                        }

                        if folder.is_expanded {
                            self.show_folder_tree(ui, store, Some(folder.id), depth + 1, on_navigate);
                        }
                    }
                    BookmarkEntry::Bookmark(bm) => {
                        let transport_icon = match bm.transport {
                            Transport::Unix => "🔌",
                            Transport::Tcp => "🌐",
                            Transport::Quic => "⚡",
                        };

                        if ui.link(format!("{} {}", transport_icon, bm.name)).clicked() {
                            *on_navigate = Some(bm.url.clone());
                        }
                    }
                }
            });
        }
    }
}
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+D` | Add current page to bookmarks |
| `Ctrl+B` | Toggle bookmarks sidebar |
| `Ctrl+Shift+B` | Open bookmark manager |
| `Ctrl+Shift+O` | Show all bookmarks |
| `Alt+Left/Right` | Navigate bookmark bar items |

---

## Storage Format

Bookmarks stored in `~/.config/servo/bookmarks.json`:

```json
{
  "version": 1,
  "folders": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "Bookmarks Bar",
      "parent_id": null,
      "position": 0,
      "is_expanded": true,
      "created_at": "2025-11-25T12:00:00Z"
    },
    {
      "id": "550e8400-e29b-41d4-a716-446655440001",
      "name": "Development",
      "parent_id": "550e8400-e29b-41d4-a716-446655440000",
      "position": 0,
      "is_expanded": false,
      "created_at": "2025-11-25T12:00:00Z"
    }
  ],
  "bookmarks": [
    {
      "id": "660e8400-e29b-41d4-a716-446655440000",
      "name": "Local UDS Server",
      "url": "http::unix///tmp/servo-sockets/localhost.sock/",
      "transport": "Unix",
      "favicon": null,
      "parent_id": "550e8400-e29b-41d4-a716-446655440001",
      "position": 0,
      "tags": ["local", "uds", "development"],
      "created_at": "2025-11-25T12:00:00Z",
      "last_visited": "2025-11-25T14:30:00Z",
      "visit_count": 42
    }
  ]
}
```

---

## Color Coding by Transport

| Transport | Icon | Color (Light) | Color (Dark) | Meaning |
|-----------|------|---------------|--------------|---------|
| TCP | 🌐 | Blue (#0078D4) | Light Blue (#60B5FF) | Network connection |
| UDS | 🔌 | Green (#107C10) | Light Green (#6CCB5F) | Local/Secure |
| QUIC | ⚡ | Purple (#881798) | Light Purple (#BA68C8) | Modern/Fast |

---

## Implementation Phases

### Phase 1: Core Bookmark Model (2-3 days)
- [ ] Create `bookmark.rs` with data structures
- [ ] Implement `BookmarkStore` with CRUD operations
- [ ] Add JSON persistence
- [ ] Write unit tests

### Phase 2: Bookmark Star Button (1 day)
- [ ] Add star button to navigation bar
- [ ] Implement quick-add functionality
- [ ] Show filled star for bookmarked pages

### Phase 3: Add Bookmark Dialog (1-2 days)
- [ ] Create modal dialog component
- [ ] Folder selection dropdown
- [ ] Tags input field
- [ ] Name auto-population from page title

### Phase 4: Bookmarks Bar (2 days)
- [ ] Horizontal bookmark bar component
- [ ] Folder dropdown menus
- [ ] Drag and drop reordering
- [ ] Quick add button

### Phase 5: Bookmarks Sidebar (2 days)
- [ ] Sidebar panel component
- [ ] Tree view with expand/collapse
- [ ] Search functionality
- [ ] Context menu (edit, delete, open in new tab)

### Phase 6: Bookmark Manager Page (2-3 days)
- [ ] Full-page bookmark manager
- [ ] Table view with sorting
- [ ] Bulk operations (delete, move)
- [ ] Import/Export functionality

### Phase 7: Polish & Integration (1-2 days)
- [ ] Keyboard shortcuts
- [ ] Favicon caching
- [ ] Sync with minibrowser state
- [ ] Performance optimization

**Total Estimated Time: 11-15 days**

---

## Visual Style Guide

### Button Styles

```
┌──────────────────────────────────────────┐
│  Primary Button    │  Accent color fill  │
│  Secondary Button  │  Subtle background  │
│  Ghost Button      │  No background      │
│  Icon Button       │  32x32, centered    │
└──────────────────────────────────────────┘
```

### Spacing

- Component padding: 8px
- Item spacing: 4-8px
- Section margins: 12-16px

### Typography

- Headers: 16px, bold
- Body: 13px, regular
- Caption: 11px, secondary color
- URL/Monospace: 12px, monospace

---

## Accessibility

1. **Keyboard Navigation** - All elements focusable with Tab
2. **Screen Reader Support** - ARIA labels for icons
3. **High Contrast** - Sufficient color contrast ratios
4. **Focus Indicators** - Clear visual focus rings
5. **Reduced Motion** - Respect system preferences

---

## Future Enhancements

1. **Bookmark Sync** - Sync across devices
2. **Smart Folders** - Auto-organize by transport type
3. **Bookmark Tags** - Enhanced filtering
4. **Thumbnail Previews** - Visual bookmark cards
5. **Reading List** - Save for later functionality
6. **Collections** - Group related bookmarks with notes
