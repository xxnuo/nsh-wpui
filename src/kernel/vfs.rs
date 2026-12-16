//! In-memory Windows Phone 8.1 Virtual File System (`Vfs`) pre-seeded with
//! standard phone directories and sample documents/media.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use nsh_core::prelude::*;

type Listener = Rc<dyn Fn()>;

/// Standard pre-seeded Windows Phone 8.1 directories.
pub const DEFAULT_DIRS: &[&str] = &[
    "/Documents",
    "/Downloads",
    "/Music",
    "/Videos",
    "/Ringtones",
    "/Pictures",
    "/Pictures/Camera Roll",
    "/Pictures/Saved Pictures",
    "/Pictures/Screenshots",
];

/// Entry kind inside [`Vfs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum VfsKind {
    /// Directory node containing child entries.
    Dir,
    /// Regular file node with MIME type and byte size.
    #[default]
    File,
}

/// Metadata descriptor for a file or directory in [`Vfs`].
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct VfsEntry {
    /// Normalized POSIX-like path (e.g. `"/Pictures/Camera Roll/WP_001.jpg"`).
    pub path: SharedString,
    /// Normalized parent directory path (`"/"` for top-level entries).
    pub parent: SharedString,
    /// File or directory basename.
    pub name: SharedString,
    /// Entry kind (`"dir"` or `"file"`).
    pub kind: VfsKind,
    /// Resolved MIME type (`"inode/directory"` for directories).
    pub mime: SharedString,
    /// Content size in bytes (`0` for directories).
    pub size: u64,
    /// Creation timestamp in Unix milliseconds.
    pub created_ms: u64,
    /// Last modification timestamp in Unix milliseconds.
    pub modified_ms: u64,
}

/// Storage usage summary grouped by Windows Phone Storage Sense categories.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct StorageUsage {
    /// Total bytes across all files in the VFS.
    pub total: u64,
    /// Bytes consumed by `image/*` files.
    pub pictures: u64,
    /// Bytes consumed by `audio/*` files.
    pub music: u64,
    /// Bytes consumed by `video/*` files.
    pub videos: u64,
    /// Bytes consumed by Office, PDF, and text documents.
    pub documents: u64,
    /// Bytes consumed by uncategorized files.
    pub other: u64,
}

#[derive(Clone)]
struct VfsNode {
    entry: VfsEntry,
    content: SharedString,
}

struct VfsInner {
    nodes: BTreeMap<String, VfsNode>,
    version: u64,
    next_id: u64,
    tick_seq: u64,
    listeners: Vec<(u64, Listener)>,
}

impl VfsInner {
    fn now_ms(&mut self) -> u64 {
        self.tick_seq = self.tick_seq.wrapping_add(1);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let ms = chrono::Local::now().timestamp_millis();
            if ms > 0 {
                return ms as u64;
            }
        }
        1_700_000_000_000_u64.saturating_add(self.tick_seq)
    }
}

/// Normalizes a POSIX-style VFS path (resolving `.` and `..`, collapsing slashes).
pub fn normalize_path(raw: &str) -> SharedString {
    let mut parts: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            parts.pop();
        } else {
            parts.push(seg);
        }
    }
    if parts.is_empty() {
        "/".into()
    } else {
        format!("/{}", parts.join("/")).into()
    }
}

/// Returns the parent directory path of `path`, or `"/"` when `path` is root.
pub fn dirname_path(raw: &str) -> SharedString {
    let norm = normalize_path(raw);
    if norm.as_ref() == "/" {
        return "/".into();
    }
    match norm.rsplit_once('/') {
        Some(("", _)) | None => "/".into(),
        Some((parent, _)) => parent.to_owned().into(),
    }
}

/// Returns the final segment of `path` (empty string for `"/"`).
pub fn basename_path(raw: &str) -> SharedString {
    let norm = normalize_path(raw);
    if norm.as_ref() == "/" {
        return "".into();
    }
    norm.rsplit('/').next().unwrap_or("").to_owned().into()
}

/// Joins `base` and `child` into a normalized VFS path.
pub fn join_path(base: &str, child: &str) -> SharedString {
    normalize_path(&format!("{base}/{child}"))
}

/// Infers a MIME type from a filename or path extension.
pub fn mime_of_path(path: &str) -> SharedString {
    let base = basename_path(path);
    let ext = base
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "txt" => "text/plain",
        "md" => "text/markdown",
        "json" => "application/json",
        "html" | "htm" => "text/html",
        "csv" => "text/csv",
        "xml" => "application/xml",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "vcf" => "text/vcard",
        "ics" => "text/calendar",
        "pdf" => "application/pdf",
        "wdoc" => "application/x-wp-document",
        "wxls" => "application/x-wp-spreadsheet",
        "one" => "application/x-wp-note",
        _ => "application/octet-stream",
    };
    mime.into()
}

/// Runtime-safe, listener-notifying Virtual File System for Windows Phone apps.
#[derive(Clone)]
pub struct Vfs {
    inner: Rc<RefCell<VfsInner>>,
}

impl Default for Vfs {
    fn default() -> Self {
        Self::new()
    }
}

impl Vfs {
    /// Creates a [`Vfs`] pre-seeded with the standard WP8.1 directory tree and sample files.
    pub fn new() -> Self {
        let vfs = Self::empty();
        vfs.seed_defaults();
        vfs
    }

    /// Creates an empty [`Vfs`] containing only the root `"/"` entry.
    pub fn empty() -> Self {
        let mut nodes = BTreeMap::new();
        let now = 1_700_000_000_000_u64;
        nodes.insert(
            "/".to_owned(),
            VfsNode {
                entry: VfsEntry {
                    path: "/".into(),
                    parent: "/".into(),
                    name: "".into(),
                    kind: VfsKind::Dir,
                    mime: "inode/directory".into(),
                    size: 0,
                    created_ms: now,
                    modified_ms: now,
                },
                content: SharedString::default(),
            },
        );
        Self {
            inner: Rc::new(RefCell::new(VfsInner {
                nodes,
                version: 0,
                next_id: 1,
                tick_seq: 0,
                listeners: Vec::new(),
            })),
        }
    }

    fn seed_defaults(&self) {
        for dir in DEFAULT_DIRS {
            let _ = self.mkdir(dir);
        }

        let welcome_doc = serde_json::json!({
            "title": "Welcome to Office Mobile",
            "author": "Lumia owner",
            "paragraphs": [
                "Windows Phone 8.1 brings Word, Excel, and OneNote together in one hub.",
                "Documents created here are stored in your local phone storage under /Documents."
            ]
        })
        .to_string();
        let _ = self.write_text(
            "/Documents/Welcome.wdoc",
            Some("application/x-wp-document"),
            &welcome_doc,
        );

        let budget_xls = serde_json::json!({
            "title": "Monthly Budget",
            "sheets": [{
                "name": "Overview",
                "rows": [
                    ["Category", "Planned", "Actual"],
                    ["Groceries", 420, 395],
                    ["Transit", 110, 98],
                    ["Utilities", 165, 160]
                ]
            }]
        })
        .to_string();
        let _ = self.write_text(
            "/Documents/Budget.wxls",
            Some("application/x-wp-spreadsheet"),
            &budget_xls,
        );

        let onenote_doc = serde_json::json!({
            "title": "Trip Checklist",
            "notebook": "Personal",
            "body": "Pack Lumia charger, offline maps for Seattle, and tripod mount.",
            "strokes": []
        })
        .to_string();
        let _ = self.write_text(
            "/Documents/Trip_Notes.one",
            Some("application/x-wp-note"),
            &onenote_doc,
        );

        let _ = self.write_text(
            "/Documents/Readme.txt",
            Some("text/plain"),
            "Windows Phone 8.1 local phone storage.\nUse Files, Photos, Music+Video, or Office to manage items here.",
        );
        let _ = self.write_text(
            "/Downloads/WP81_Quick_Start.txt",
            Some("text/plain"),
            "Quick tips: Swipe left for App List. Pull down from the top for Action Center. Hold Back for Task Switcher.",
        );

        let _ = self.write_text(
            "/Pictures/Camera Roll/WP_20140402_001.jpg",
            Some("image/jpeg"),
            "photo-metadata:scene=Waterfront;camera=Lumia 930;iso=100;shutter=1/500",
        );
        let _ = self.write_text(
            "/Pictures/Camera Roll/WP_20140402_002.jpg",
            Some("image/jpeg"),
            "photo-metadata:scene=Pike Place;camera=Lumia 930;iso=200;shutter=1/250",
        );
        let _ = self.write_text(
            "/Pictures/Saved Pictures/Seattle_Skyline.jpg",
            Some("image/jpeg"),
            "photo-metadata:scene=Space Needle Dusk;camera=Lumia 1020;iso=400;shutter=1/60",
        );
        let _ = self.write_text(
            "/Pictures/Screenshots/Start_Screen.png",
            Some("image/png"),
            "screenshot-metadata:resolution=1080x1920;layout=6-column",
        );

        let _ = self.write_text(
            "/Music/Metro_Pulse.mp3",
            Some("audio/mpeg"),
            "audio-metadata:title=Metro Pulse;artist=Zune Sessions;album=Live Tiles;duration=214",
        );
        let _ = self.write_text(
            "/Music/Lumia_Acoustic.mp3",
            Some("audio/mpeg"),
            "audio-metadata:title=Lumia Acoustic;artist=Seattle Sound;album=Cyan Skies;duration=186",
        );

        let _ = self.write_text(
            "/Ringtones/Nokia_Tune.wav",
            Some("audio/wav"),
            "ringtone-metadata:name=Nokia Tune;duration=14",
        );
        let _ = self.write_text(
            "/Ringtones/Xylophone.wav",
            Some("audio/wav"),
            "ringtone-metadata:name=Xylophone;duration=3",
        );

        let _ = self.write_text(
            "/Videos/Lumia_Showcase.mp4",
            Some("video/mp4"),
            "video-metadata:title=Lumia PureView Reel;duration=45;resolution=1080p",
        );
    }

    /// Lists direct children of `dir` (directories first, then case-insensitive name order).
    pub fn list(&self, dir: &str) -> Vec<VfsEntry> {
        let dir = normalize_path(dir);
        let inner = self.inner.borrow();
        let mut items: Vec<VfsEntry> = inner
            .nodes
            .values()
            .filter(|n| n.entry.path.as_ref() != "/" && n.entry.parent == dir)
            .map(|n| n.entry.clone())
            .collect();
        items.sort_by(|a, b| match (a.kind, b.kind) {
            (VfsKind::Dir, VfsKind::File) => std::cmp::Ordering::Less,
            (VfsKind::File, VfsKind::Dir) => std::cmp::Ordering::Greater,
            _ => a
                .name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase()),
        });
        items
    }

    /// Returns metadata for `path`, or `None` if it does not exist.
    pub fn stat(&self, path: &str) -> Option<VfsEntry> {
        let norm = normalize_path(path);
        self.inner
            .borrow()
            .nodes
            .get(norm.as_ref())
            .map(|n| n.entry.clone())
    }

    /// Returns `true` if `path` exists in the VFS.
    pub fn exists(&self, path: &str) -> bool {
        let norm = normalize_path(path);
        self.inner.borrow().nodes.contains_key(norm.as_ref())
    }

    /// Creates directory `path` and any missing parent directories.
    pub fn mkdir(&self, path: &str) -> Result<VfsEntry, SharedString> {
        let norm = normalize_path(path);
        let (entry, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let entry = Self::mkdir_inner(&mut inner, &norm)?;
            inner.version = inner.version.wrapping_add(1);
            let listeners = Self::listeners_snapshot(&inner);
            (entry, listeners)
        };
        Self::notify_all(listeners);
        Ok(entry)
    }

    fn mkdir_inner(inner: &mut VfsInner, norm: &str) -> Result<VfsEntry, SharedString> {
        if let Some(existing) = inner.nodes.get(norm) {
            if existing.entry.kind != VfsKind::Dir {
                return Err(format!("not a directory: {norm}").into());
            }
            return Ok(existing.entry.clone());
        }
        let parent = dirname_path(norm);
        if parent.as_ref() != norm {
            Self::mkdir_inner(inner, &parent)?;
        }
        let now = inner.now_ms();
        let entry = VfsEntry {
            path: norm.to_owned().into(),
            parent,
            name: basename_path(norm),
            kind: VfsKind::Dir,
            mime: "inode/directory".into(),
            size: 0,
            created_ms: now,
            modified_ms: now,
        };
        inner.nodes.insert(
            norm.to_owned(),
            VfsNode {
                entry: entry.clone(),
                content: SharedString::default(),
            },
        );
        Ok(entry)
    }

    /// Writes UTF-8 `content` to `path`, creating parent directories automatically.
    pub fn write_text(
        &self,
        path: &str,
        mime: Option<&str>,
        content: &str,
    ) -> Result<VfsEntry, SharedString> {
        let norm = normalize_path(path);
        if norm.as_ref() == "/" {
            return Err("cannot write to root directory".into());
        }
        let (entry, listeners) = {
            let mut inner = self.inner.borrow_mut();
            if let Some(existing) = inner.nodes.get(norm.as_ref())
                && existing.entry.kind == VfsKind::Dir
            {
                return Err(format!("path is a directory: {norm}").into());
            }
            let parent = dirname_path(&norm);
            Self::mkdir_inner(&mut inner, &parent)?;
            let now = inner.now_ms();
            let created_ms = inner
                .nodes
                .get(norm.as_ref())
                .map(|n| n.entry.created_ms)
                .unwrap_or(now);
            let resolved_mime: SharedString = match mime {
                Some(m) if !m.trim().is_empty() => SharedString::from(m.trim().to_owned()),
                _ => mime_of_path(&norm),
            };
            let entry = VfsEntry {
                path: norm.clone(),
                parent,
                name: basename_path(&norm),
                kind: VfsKind::File,
                mime: resolved_mime,
                size: content.len() as u64,
                created_ms,
                modified_ms: now,
            };
            inner.nodes.insert(
                norm.to_string(),
                VfsNode {
                    entry: entry.clone(),
                    content: content.to_owned().into(),
                },
            );
            inner.version = inner.version.wrapping_add(1);
            let listeners = Self::listeners_snapshot(&inner);
            (entry, listeners)
        };
        Self::notify_all(listeners);
        Ok(entry)
    }

    /// Reads the UTF-8 text content of file `path`.
    pub fn read_text(&self, path: &str) -> Result<SharedString, SharedString> {
        let norm = normalize_path(path);
        let inner = self.inner.borrow();
        let node = inner
            .nodes
            .get(norm.as_ref())
            .ok_or_else(|| SharedString::from(format!("file not found: {norm}")))?;
        if node.entry.kind == VfsKind::Dir {
            return Err(format!("cannot read directory as text: {norm}").into());
        }
        Ok(node.content.clone())
    }

    /// Removes a file or recursively removes a directory (refuses `"/"`).
    pub fn remove(&self, path: &str) -> Result<(), SharedString> {
        let norm = normalize_path(path);
        if norm.as_ref() == "/" {
            return Err("cannot remove root directory".into());
        }
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            let Some(target) = inner.nodes.get(norm.as_ref()).cloned() else {
                return Err(format!("not found: {norm}").into());
            };
            if target.entry.kind == VfsKind::Dir {
                let prefix = format!("{norm}/");
                let keys: Vec<String> = inner
                    .nodes
                    .keys()
                    .filter(|k| k.as_str() == norm.as_ref() || k.starts_with(&prefix))
                    .cloned()
                    .collect();
                for key in keys {
                    inner.nodes.remove(&key);
                }
            } else {
                inner.nodes.remove(norm.as_ref());
            }
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
        Ok(())
    }

    /// Renames `path` in place within its parent directory.
    pub fn rename(&self, path: &str, new_name: &str) -> Result<VfsEntry, SharedString> {
        let clean_name = new_name.trim().trim_matches('/');
        if clean_name.is_empty()
            || clean_name == "."
            || clean_name == ".."
            || clean_name.contains('/')
        {
            return Err(format!("invalid file name `{new_name}`").into());
        }
        let norm = normalize_path(path);
        if norm.as_ref() == "/" {
            return Err("cannot rename root directory".into());
        }
        let dest = join_path(&dirname_path(&norm), clean_name);
        self.move_path(&norm, &dest)
    }

    /// Moves a file or directory tree from `from` to `to`.
    pub fn move_path(&self, from: &str, to: &str) -> Result<VfsEntry, SharedString> {
        let from_norm = normalize_path(from);
        let to_norm = normalize_path(to);
        if from_norm.as_ref() == "/" || to_norm.as_ref() == "/" {
            return Err("cannot move root directory".into());
        }
        if from_norm == to_norm {
            return self
                .stat(&from_norm)
                .ok_or_else(|| SharedString::from(format!("not found: {from_norm}")));
        }
        let subtree_prefix = format!("{from_norm}/");
        if to_norm.starts_with(&subtree_prefix) {
            return Err("cannot move a folder into itself".into());
        }
        let (entry, listeners) = {
            let mut inner = self.inner.borrow_mut();
            if !inner.nodes.contains_key(from_norm.as_ref()) {
                return Err(format!("not found: {from_norm}").into());
            }
            if inner.nodes.contains_key(to_norm.as_ref()) {
                return Err(format!("destination already exists: {to_norm}").into());
            }
            let parent = dirname_path(&to_norm);
            Self::mkdir_inner(&mut inner, &parent)?;

            let keys: Vec<String> = inner
                .nodes
                .keys()
                .filter(|k| k.as_str() == from_norm.as_ref() || k.starts_with(&subtree_prefix))
                .cloned()
                .collect();

            let mut moved = Vec::with_capacity(keys.len());
            for key in keys {
                if let Some(mut node) = inner.nodes.remove(&key) {
                    let suffix = &key[from_norm.len()..];
                    let new_path: SharedString = format!("{to_norm}{suffix}").into();
                    node.entry.path = new_path.clone();
                    node.entry.parent = dirname_path(&new_path);
                    node.entry.name = basename_path(&new_path);
                    moved.push((new_path.to_string(), node));
                }
            }
            for (new_key, node) in moved {
                inner.nodes.insert(new_key, node);
            }
            let result_entry = inner
                .nodes
                .get(to_norm.as_ref())
                .map(|n| n.entry.clone())
                .expect("moved entry missing");
            inner.version = inner.version.wrapping_add(1);
            let listeners = Self::listeners_snapshot(&inner);
            (result_entry, listeners)
        };
        Self::notify_all(listeners);
        Ok(entry)
    }

    /// Copies a file or directory tree from `from` to `to`.
    pub fn copy_path(&self, from: &str, to: &str) -> Result<VfsEntry, SharedString> {
        let from_norm = normalize_path(from);
        let to_norm = normalize_path(to);
        if from_norm.as_ref() == "/" || to_norm.as_ref() == "/" {
            return Err("cannot copy root directory".into());
        }
        if from_norm == to_norm {
            return Err(format!("cannot copy `{from_norm}` onto itself").into());
        }
        let subtree_prefix = format!("{from_norm}/");
        if to_norm.starts_with(&subtree_prefix) {
            return Err("cannot copy a folder into itself".into());
        }
        let (entry, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let Some(src_kind) = inner.nodes.get(from_norm.as_ref()).map(|n| n.entry.kind) else {
                return Err(format!("not found: {from_norm}").into());
            };
            if let Some(dest) = inner.nodes.get(to_norm.as_ref()) {
                if dest.entry.kind == VfsKind::Dir {
                    return Err(format!("cannot overwrite directory: {to_norm}").into());
                }
                if src_kind != dest.entry.kind {
                    return Err(format!("destination already exists: {to_norm}").into());
                }
            }
            let parent = dirname_path(&to_norm);
            Self::mkdir_inner(&mut inner, &parent)?;

            let snapshot: Vec<(String, VfsNode)> = inner
                .nodes
                .iter()
                .filter(|(k, _)| k.as_str() == from_norm.as_ref() || k.starts_with(&subtree_prefix))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();

            let now = inner.now_ms();
            for (key, mut node) in snapshot {
                let suffix = &key[from_norm.len()..];
                let new_path: SharedString = format!("{to_norm}{suffix}").into();
                node.entry.path = new_path.clone();
                node.entry.parent = dirname_path(&new_path);
                node.entry.name = basename_path(&new_path);
                node.entry.created_ms = now;
                node.entry.modified_ms = now;
                inner.nodes.insert(new_path.to_string(), node);
            }
            let result_entry = inner
                .nodes
                .get(to_norm.as_ref())
                .map(|n| n.entry.clone())
                .expect("copied entry missing");
            inner.version = inner.version.wrapping_add(1);
            let listeners = Self::listeners_snapshot(&inner);
            (result_entry, listeners)
        };
        Self::notify_all(listeners);
        Ok(entry)
    }

    /// Recursively collects all entries strictly beneath `dir`.
    pub fn walk(&self, dir: &str) -> Vec<VfsEntry> {
        let dir = normalize_path(dir);
        let prefix = if dir.as_ref() == "/" {
            "/".to_owned()
        } else {
            format!("{dir}/")
        };
        self.inner
            .borrow()
            .nodes
            .values()
            .filter(|n| n.entry.path != dir && n.entry.path.starts_with(&prefix))
            .map(|n| n.entry.clone())
            .collect()
    }

    /// Finds all files whose MIME type begins with `mime_prefix` (newest first).
    pub fn find_by_mime(&self, mime_prefix: &str) -> Vec<VfsEntry> {
        let prefix = mime_prefix.trim().to_ascii_lowercase();
        let mut matches: Vec<VfsEntry> = self
            .inner
            .borrow()
            .nodes
            .values()
            .filter(|n| {
                n.entry.kind == VfsKind::File
                    && n.entry.mime.to_ascii_lowercase().starts_with(&prefix)
            })
            .map(|n| n.entry.clone())
            .collect();
        matches.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
        matches
    }

    /// Returns a path that does not currently exist (`"photo.jpg"` -> `"photo (2).jpg"`).
    pub fn unique_path(&self, path: &str) -> SharedString {
        let norm = normalize_path(path);
        if !self.exists(&norm) {
            return norm;
        }
        let dir = dirname_path(&norm);
        let base = basename_path(&norm);
        let (stem, ext) = match base.rsplit_once('.') {
            Some((s, e)) if !s.is_empty() => (s.to_owned(), format!(".{e}")),
            _ => (base.to_string(), String::new()),
        };
        let mut n = 2_u32;
        loop {
            let candidate = join_path(&dir, &format!("{stem} ({n}){ext}"));
            if !self.exists(&candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Computes total and per-category byte usage across all files in [`Vfs`].
    pub fn usage_by_category(&self) -> StorageUsage {
        let inner = self.inner.borrow();
        let mut usage = StorageUsage::default();
        for node in inner.nodes.values() {
            if node.entry.kind != VfsKind::File {
                continue;
            }
            let sz = node.entry.size;
            usage.total = usage.total.saturating_add(sz);
            let mime = node.entry.mime.to_ascii_lowercase();
            if mime.starts_with("image/") {
                usage.pictures = usage.pictures.saturating_add(sz);
            } else if mime.starts_with("audio/") {
                usage.music = usage.music.saturating_add(sz);
            } else if mime.starts_with("video/") {
                usage.videos = usage.videos.saturating_add(sz);
            } else if mime.starts_with("text/")
                || mime.contains("document")
                || mime.contains("spreadsheet")
                || mime.contains("x-wp-")
                || mime == "application/pdf"
            {
                usage.documents = usage.documents.saturating_add(sz);
            } else {
                usage.other = usage.other.saturating_add(sz);
            }
        }
        usage
    }

    /// Monotonic revision counter incremented on every VFS mutation.
    pub fn version(&self) -> u64 {
        self.inner.borrow().version
    }

    /// Registers a change listener and returns its subscription id.
    pub fn subscribe(&self, listener: impl Fn() + 'static) -> u64 {
        let mut inner = self.inner.borrow_mut();
        let id = inner.next_id;
        inner.next_id += 1;
        inner.listeners.push((id, Rc::new(listener)));
        id
    }

    /// Unregisters a previously registered listener id.
    pub fn unsubscribe(&self, id: u64) {
        self.inner.borrow_mut().listeners.retain(|(i, _)| *i != id);
    }

    fn listeners_snapshot(inner: &VfsInner) -> Vec<Listener> {
        inner.listeners.iter().map(|(_, cb)| cb.clone()).collect()
    }

    fn notify_all(listeners: Vec<Listener>) {
        for cb in listeners {
            cb();
        }
    }
}
