//! Live Tile store, Action Center notification bus, and Windows Phone app lifecycle / backstack.

use std::{cell::RefCell, collections::HashSet, rc::Rc};

use nsh_core::prelude::*;

use crate::{
    foundation::icons::IconName,
    kernel::manifest::{AppCategory, AppManifest, builtin_manifests},
    theme::{ActiveWpTheme, WpAccent},
    ui::{
        overlays::{Toast, toast_with},
        shells::{StartTileItem, StartTileSize},
    },
};

pub use crate::ui::overlays::NotificationItem;

type Listener = Rc<dyn Fn()>;

// ============================================================================
// 1. LiveTileStore
// ============================================================================

/// Incremental live-tile update payload pushed by apps or background services.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct LiveTileUpdate {
    /// Updated primary tile label.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Secondary live status line shown on medium/wide/large faces.
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    /// Updated numeric badge count (`Some(0)` clears the badge).
    #[prop(skip_none)]
    pub count: Option<u32>,
    /// Explicitly clears the numeric badge when `true`.
    #[prop(default)]
    pub clear_count: bool,
    /// Back-face headline for flipping Live Tiles.
    #[prop(skip_none)]
    pub back_title: Option<SharedString>,
    /// Back-face body text for flipping Live Tiles.
    #[prop(skip_none)]
    pub back_content: Option<SharedString>,
    /// Optional icon override.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Optional WP8 accent override.
    #[prop(skip_none)]
    pub accent: Option<WpAccent>,
    /// Presentation template hint (`"iconic"`, `"flip"`, `"cycle"`).
    #[prop(skip_none)]
    pub mode: Option<SharedString>,
    /// Whether the tile uses Windows Phone transparent parallax background styling.
    #[prop(skip_none)]
    pub transparent: Option<bool>,
    /// Hints that M5/Start Screen should render this tile at Large (`4x4`) size when supported.
    #[prop(skip_none)]
    pub prefer_large: Option<bool>,
    /// Child tile ids when representing a Windows Phone Live Folder.
    #[prop(skip_none)]
    pub children_ids: Option<Vec<SharedString>>,
}

impl LiveTileUpdate {
    /// Creates an empty [`LiveTileUpdate`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the tile badge count.
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    /// Sets the secondary live status line.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the flip back-face title and content.
    pub fn back(
        mut self,
        title: impl Into<SharedString>,
        content: impl Into<SharedString>,
    ) -> Self {
        self.back_title = Some(title.into());
        self.back_content = Some(content.into());
        self
    }

    /// Sets the presentation mode hint (`"iconic"`, `"flip"`, `"cycle"`).
    pub fn mode(mut self, mode: impl Into<SharedString>) -> Self {
        self.mode = Some(mode.into());
        self
    }
}

/// Canonical pinned Live Tile record stored in [`LiveTileStore`].
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct LiveTileRecord {
    /// Unique tile identifier (matches app id for primary tiles).
    pub id: SharedString,
    /// Target application identifier launched when tapped.
    pub app_id: SharedString,
    /// Primary tile title.
    pub title: SharedString,
    /// Base tile size (`small`, `medium`, `wide`).
    #[prop(default)]
    pub size: StartTileSize,
    /// Optional tile icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Optional numeric badge counter.
    #[prop(skip_none)]
    pub count: Option<u32>,
    /// Optional WP8 accent override.
    #[prop(skip_none)]
    pub accent: Option<WpAccent>,
    /// Secondary live status line.
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    /// Back-face headline for flip tiles.
    #[prop(skip_none)]
    pub back_title: Option<SharedString>,
    /// Back-face body text for flip tiles.
    #[prop(skip_none)]
    pub back_content: Option<SharedString>,
    /// Child tile ids for Windows Phone Live Folders.
    #[prop(default)]
    pub children_ids: Vec<SharedString>,
    /// Whether this tile opts into Windows Phone transparent parallax styling.
    #[prop(default)]
    pub transparent: bool,
    /// Whether this tile prefers Large (`4x4`) projection in Start Screen.
    #[prop(default)]
    pub prefer_large: bool,
    /// Live tile template mode (`"iconic"`, `"flip"`, `"cycle"`).
    #[prop(default = "iconic".into())]
    pub mode: SharedString,
}

impl LiveTileRecord {
    /// Creates a new [`LiveTileRecord`] from a [`StartTileItem`].
    pub fn from_start_tile(item: &StartTileItem) -> Self {
        Self {
            id: item.id.clone(),
            app_id: item.id.clone(),
            title: item.title.clone(),
            size: item.size,
            icon: item.icon,
            count: item.count,
            accent: item.accent,
            subtitle: item.subtitle.clone(),
            back_title: item.back_title.clone(),
            back_content: item.back_content.clone(),
            children_ids: item.children.iter().map(|c| c.id.clone()).collect(),
            transparent: item.transparent,
            prefer_large: item.size == StartTileSize::Large,
            mode: "iconic".into(),
        }
    }

    /// Projects this record onto a [`StartTileItem`].
    pub fn to_start_tile_item(&self) -> StartTileItem {
        let size = if self.prefer_large {
            StartTileSize::Large
        } else {
            self.size
        };
        let mut item = StartTileItem::new(self.id.clone(), self.title.clone())
            .size(size)
            .transparent(self.transparent);
        item.icon = self.icon;
        item.count = self.count;
        item.accent = self.accent;
        item.subtitle = self.subtitle.clone();
        item.back_title = self.back_title.clone();
        item.back_content = self.back_content.clone();
        item
    }
}

struct LiveTileStoreInner {
    records: Vec<LiveTileRecord>,
    version: u64,
    next_id: u64,
    listeners: Vec<(u64, Listener)>,
}

/// Runtime-safe, listener-notifying store for pinned Start Screen Live Tiles.
#[derive(Clone)]
pub struct LiveTileStore {
    inner: Rc<RefCell<LiveTileStoreInner>>,
}

impl Default for LiveTileStore {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveTileStore {
    /// Creates a [`LiveTileStore`] pre-seeded from [`builtin_manifests`].
    pub fn new() -> Self {
        Self::from_manifests(&builtin_manifests())
    }

    /// Creates a [`LiveTileStore`] pre-seeded with all manifests specifying `default_tile_size`.
    pub fn from_manifests(manifests: &[AppManifest]) -> Self {
        let mut pinned: Vec<&AppManifest> = manifests
            .iter()
            .filter(|m| m.default_tile_size.is_some())
            .collect();
        pinned.sort_by_key(|m| m.tile_order);

        let mut records: Vec<LiveTileRecord> = pinned
            .into_iter()
            .map(|m| LiveTileRecord {
                id: m.id.clone(),
                app_id: m.id.clone(),
                title: m.name.clone(),
                size: m.default_tile_size.unwrap_or(StartTileSize::Medium),
                icon: Some(m.icon),
                count: None,
                accent: m.accent,
                subtitle: None,
                back_title: None,
                back_content: None,
                children_ids: Vec::new(),
                transparent: false,
                prefer_large: false,
                mode: "iconic".into(),
            })
            .collect();

        // Seed realistic initial Windows Phone live tile data for key hubs.
        for rec in &mut records {
            match rec.id.as_ref() {
                "outlook" => {
                    rec.count = Some(3);
                    rec.back_title = Some("Project Metro".into());
                    rec.back_content = Some("Design review starts at 2:00 PM".into());
                    rec.mode = "flip".into();
                }
                "messaging" => {
                    rec.count = Some(1);
                    rec.back_title = Some("Alex".into());
                    rec.back_content = Some("Coffee near Pike Place?".into());
                    rec.mode = "flip".into();
                }
                "calendar" => {
                    rec.subtitle = Some("Team Sync 2:00 PM".into());
                    rec.back_title = Some("2:00 PM - 3:00 PM".into());
                    rec.back_content = Some("Studio B / Redmond".into());
                    rec.mode = "flip".into();
                }
                "weather" => {
                    rec.subtitle = Some("72F Partly Sunny / Seattle".into());
                    rec.back_title = Some("Seattle Forecast".into());
                    rec.back_content = Some("High 74F / Low 58F".into());
                    rec.mode = "flip".into();
                }
                _ => {}
            }
        }

        Self {
            inner: Rc::new(RefCell::new(LiveTileStoreInner {
                records,
                version: 0,
                next_id: 1,
                listeners: Vec::new(),
            })),
        }
    }

    /// Returns all pinned tiles projected onto [`StartTileItem`]s (including Live Folder children).
    pub fn tiles(&self) -> Vec<StartTileItem> {
        let inner = self.inner.borrow();
        inner
            .records
            .iter()
            .map(|rec| {
                let mut item = rec.to_start_tile_item();
                if !rec.children_ids.is_empty() {
                    item.children = rec
                        .children_ids
                        .iter()
                        .map(|cid| {
                            inner
                                .records
                                .iter()
                                .find(|r| r.id == *cid)
                                .map(LiveTileRecord::to_start_tile_item)
                                .unwrap_or_else(|| StartTileItem::new(cid.clone(), cid.clone()))
                        })
                        .collect();
                }
                item
            })
            .collect()
    }

    /// Returns all full [`LiveTileRecord`] entries in Start grid order.
    pub fn records(&self) -> Vec<LiveTileRecord> {
        self.inner.borrow().records.clone()
    }

    /// Returns a single [`LiveTileRecord`] by tile `id`.
    pub fn record(&self, id: &str) -> Option<LiveTileRecord> {
        self.inner
            .borrow()
            .records
            .iter()
            .find(|r| r.id.as_ref() == id)
            .cloned()
    }

    /// Returns `true` if `id` is currently pinned on Start.
    pub fn is_pinned(&self, id: &str) -> bool {
        self.inner
            .borrow()
            .records
            .iter()
            .any(|r| r.id.as_ref() == id)
    }

    /// Pins a [`StartTileItem`] to Start if not already pinned.
    pub fn pin(&self, item: StartTileItem) {
        self.pin_record(LiveTileRecord::from_start_tile(&item));
    }

    /// Pins a [`LiveTileRecord`] to Start (or replaces an existing record with the same `id`).
    pub fn pin_record(&self, record: LiveTileRecord) {
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            if let Some(existing) = inner.records.iter_mut().find(|r| r.id == record.id) {
                *existing = record;
            } else {
                inner.records.push(record);
            }
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
    }

    /// Unpins the tile identified by `id` (returns `true` if removed).
    pub fn unpin(&self, id: &str) -> bool {
        let (removed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let before = inner.records.len();
            inner.records.retain(|r| r.id.as_ref() != id);
            let removed = inner.records.len() != before;
            if removed {
                inner.version = inner.version.wrapping_add(1);
                (true, Self::listeners_snapshot(&inner))
            } else {
                (false, Vec::new())
            }
        };
        Self::notify_all(listeners);
        removed
    }

    /// Resizes the tile identified by `id` to `size`.
    pub fn resize(&self, id: &str, size: StartTileSize) -> bool {
        let (changed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let mut changed = false;
            if let Some(rec) = inner.records.iter_mut().find(|r| r.id.as_ref() == id) {
                rec.size = size;
                rec.prefer_large = false;
                changed = true;
            }
            if changed {
                inner.version = inner.version.wrapping_add(1);
                (true, Self::listeners_snapshot(&inner))
            } else {
                (false, Vec::new())
            }
        };
        Self::notify_all(listeners);
        changed
    }

    /// Moves tile `id` to `to_index` within the Start Screen tile list.
    pub fn reorder(&self, id: &str, to_index: usize) -> bool {
        let (changed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let Some(from_idx) = inner.records.iter().position(|r| r.id.as_ref() == id) else {
                return false;
            };
            let len = inner.records.len();
            let target = to_index.min(len.saturating_sub(1));
            if from_idx == target {
                return false;
            }
            let item = inner.records.remove(from_idx);
            inner.records.insert(target, item);
            inner.version = inner.version.wrapping_add(1);
            (true, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        changed
    }

    /// Applies an incremental [`LiveTileUpdate`] to the tile identified by `id`.
    pub fn push_update(&self, id: &str, update: LiveTileUpdate) -> bool {
        let (changed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let Some(rec) = inner.records.iter_mut().find(|r| r.id.as_ref() == id) else {
                return false;
            };
            if let Some(title) = update.title {
                rec.title = title;
            }
            if let Some(subtitle) = update.subtitle {
                rec.subtitle = if subtitle.is_empty() {
                    None
                } else {
                    Some(subtitle)
                };
            }
            if update.clear_count {
                rec.count = None;
            } else if let Some(count) = update.count {
                rec.count = (count > 0).then_some(count);
            }
            if let Some(back_title) = update.back_title {
                rec.back_title = if back_title.is_empty() {
                    None
                } else {
                    Some(back_title)
                };
            }
            if let Some(back_content) = update.back_content {
                rec.back_content = if back_content.is_empty() {
                    None
                } else {
                    Some(back_content)
                };
            }
            if let Some(icon) = update.icon {
                rec.icon = Some(icon);
            }
            if let Some(accent) = update.accent {
                rec.accent = Some(accent);
            }
            if let Some(mode) = update.mode {
                rec.mode = mode;
            }
            if let Some(transparent) = update.transparent {
                rec.transparent = transparent;
            }
            if let Some(prefer_large) = update.prefer_large {
                rec.prefer_large = prefer_large;
            }
            if let Some(children_ids) = update.children_ids {
                rec.children_ids = children_ids;
            }
            inner.version = inner.version.wrapping_add(1);
            (true, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        changed
    }

    /// Monotonic revision counter incremented on every tile layout or data update.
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

    fn listeners_snapshot(inner: &LiveTileStoreInner) -> Vec<Listener> {
        inner.listeners.iter().map(|(_, cb)| cb.clone()).collect()
    }

    fn notify_all(listeners: Vec<Listener>) {
        for cb in listeners {
            cb();
        }
    }
}

// ============================================================================
// 2. ActionCenterBus
// ============================================================================

#[derive(Clone)]
struct NotificationRecord {
    item: NotificationItem,
    app_id: SharedString,
    args: Option<SharedString>,
    read: bool,
}

struct ActionCenterBusInner {
    items: Vec<NotificationRecord>,
    pending_toasts: Vec<(SharedString, NotificationItem)>,
    version: u64,
    next_id: u64,
    next_notif_seq: u64,
    listeners: Vec<(u64, Listener)>,
}

/// Runtime-safe notification feed and toast bus backing Windows Phone Action Center.
#[derive(Clone)]
pub struct ActionCenterBus {
    inner: Rc<RefCell<ActionCenterBusInner>>,
}

impl Default for ActionCenterBus {
    fn default() -> Self {
        Self::new()
    }
}

impl ActionCenterBus {
    /// Creates an empty [`ActionCenterBus`].
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(ActionCenterBusInner {
                items: Vec::new(),
                pending_toasts: Vec::new(),
                version: 0,
                next_id: 1,
                next_notif_seq: 1,
                listeners: Vec::new(),
            })),
        }
    }

    /// Returns all active notifications ordered newest-first.
    pub fn notifications(&self) -> Vec<NotificationItem> {
        self.inner
            .borrow()
            .items
            .iter()
            .map(|r| r.item.clone())
            .collect()
    }

    /// Pushes a notification onto the Action Center feed and fires an interactive
    /// top toast banner when running inside an active reactive runtime.
    pub fn push(&self, item: NotificationItem) -> SharedString {
        let app_id = item.app.clone();
        self.push_with_args(app_id, item, None, true)
    }

    /// Pushes a notification with explicit `app_id`, launch `args`, and toast preference.
    pub fn push_with_args(
        &self,
        app_id: impl Into<SharedString>,
        mut item: NotificationItem,
        args: Option<SharedString>,
        fire_toast: bool,
    ) -> SharedString {
        let app_id = app_id.into();
        let (id, toast_payload, deferred, listeners) = {
            let mut inner = self.inner.borrow_mut();
            if item.id.is_empty() {
                let seq = inner.next_notif_seq;
                inner.next_notif_seq += 1;
                item.id = format!("notif-{seq}").into();
            }
            if item.time.is_none() {
                item.time = Some("now".into());
            }
            let id = item.id.clone();
            let toast_payload = item.clone();
            let deferred = crate::kernel::is_runtime_deferred();
            inner.items.insert(
                0,
                NotificationRecord {
                    item,
                    app_id,
                    args,
                    read: false,
                },
            );
            if inner.items.len() > 50 {
                inner.items.truncate(50);
            }
            if fire_toast && deferred {
                inner.pending_toasts.push((id.clone(), toast_payload.clone()));
                if inner.pending_toasts.len() > 50 {
                    let overflow = inner.pending_toasts.len() - 50;
                    inner.pending_toasts.drain(..overflow);
                }
            }
            inner.version = inner.version.wrapping_add(1);
            let listeners = Self::listeners_snapshot(&inner);
            (id, toast_payload, deferred, listeners)
        };

        if fire_toast
            && !deferred
            && nsh_core::prelude::try_global::<ActiveWpTheme>().is_some()
        {
            Self::fire_toast_banner(id.clone(), toast_payload);
        }

        Self::notify_all(listeners);
        id
    }

    fn fire_toast_banner(id: SharedString, payload: NotificationItem) {
        let mut toast = Toast::new(payload.title).id(id);
        if let Some(desc) = payload.body {
            toast = toast.description(desc);
        }
        toast_with(toast);
    }

    /// Flushes any queued toast banners onto the active reactive runtime.
    pub fn flush_pending_toasts(&self) {
        let queued: Vec<(SharedString, NotificationItem)> = {
            let mut inner = self.inner.borrow_mut();
            std::mem::take(&mut inner.pending_toasts)
        };
        if queued.is_empty() || nsh_core::prelude::try_global::<ActiveWpTheme>().is_none() {
            return;
        }
        for (id, payload) in queued {
            Self::fire_toast_banner(id, payload);
        }
    }

    /// Dismisses a single notification by `id`.
    pub fn dismiss(&self, id: &str) -> bool {
        let (removed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let before = inner.items.len();
            inner.items.retain(|r| r.item.id.as_ref() != id);
            let removed = inner.items.len() != before;
            if removed {
                inner.version = inner.version.wrapping_add(1);
                (true, Self::listeners_snapshot(&inner))
            } else {
                (false, Vec::new())
            }
        };
        Self::notify_all(listeners);
        removed
    }

    /// Clears all notifications from Action Center.
    pub fn clear_all(&self) {
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            if inner.items.is_empty() {
                return;
            }
            inner.items.clear();
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
    }

    /// Clears all notifications belonging to `app_id`.
    pub fn clear_app(&self, app_id: &str) {
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            let before = inner.items.len();
            inner.items.retain(|r| !Self::matches_app(r, app_id));
            if inner.items.len() == before {
                return;
            }
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
    }

    /// Returns the unread notification count for `app_id`, or total unread count when `None`.
    pub fn unread_count(&self, app_id: Option<&str>) -> u32 {
        let inner = self.inner.borrow();
        inner
            .items
            .iter()
            .filter(|r| !r.read && app_id.is_none_or(|id| Self::matches_app(r, id)))
            .count() as u32
    }

    /// Marks notifications matching `app_id` (or all notifications when `None`) as read.
    pub fn mark_read(&self, app_id: Option<&str>) {
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            let mut changed = false;
            for rec in &mut inner.items {
                if !rec.read && app_id.is_none_or(|id| Self::matches_app(rec, id)) {
                    rec.read = true;
                    changed = true;
                }
            }
            if !changed {
                return;
            }
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
    }

    /// Returns optional launch arguments associated with notification `id`.
    pub fn args_for(&self, id: &str) -> Option<SharedString> {
        self.inner
            .borrow()
            .items
            .iter()
            .find(|r| r.item.id.as_ref() == id)
            .and_then(|r| r.args.clone())
    }

    /// Monotonic revision counter incremented on every notification change.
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

    fn matches_app(rec: &NotificationRecord, app_id: &str) -> bool {
        rec.app_id.eq_ignore_ascii_case(app_id) || rec.item.app.eq_ignore_ascii_case(app_id)
    }

    fn listeners_snapshot(inner: &ActionCenterBusInner) -> Vec<Listener> {
        inner.listeners.iter().map(|(_, cb)| cb.clone()).collect()
    }

    fn notify_all(listeners: Vec<Listener>) {
        for cb in listeners {
            cb();
        }
    }
}

// ============================================================================
// 3. AppLifecycle
// ============================================================================

/// Execution state of a running Windows Phone application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum AppState {
    /// Active foreground execution state.
    #[default]
    Running,
    /// Tombstoned / suspended background state preserved for fast resume and Task Switcher.
    Suspended,
}

/// Snapshot of an active or suspended running application instance.
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct RunningApp {
    /// Application identifier.
    pub id: SharedString,
    /// Display name.
    pub name: SharedString,
    /// Application icon.
    pub icon: IconName,
    /// Optional WP8 accent override.
    #[prop(skip_none)]
    pub accent: Option<WpAccent>,
    /// Execution state (`running` or `suspended`).
    #[prop(default)]
    pub state: AppState,
    /// Optional launch arguments string.
    #[prop(skip_none)]
    pub args: Option<SharedString>,
    /// Opener app id that launched this app (used for Windows Phone Back key chaining).
    #[prop(skip_none)]
    pub opener: Option<SharedString>,
    /// Whether this app prefers fullscreen chrome hiding.
    #[prop(default)]
    pub fullscreen: bool,
    /// `true` when this instance is currently in the foreground.
    #[prop(default)]
    pub active: bool,
}

const MAX_RUNNING_APPS: usize = 7;

struct AppLifecycleInner {
    catalog: Vec<AppManifest>,
    installed: HashSet<String>,
    new_apps: Vec<SharedString>,
    running: Vec<RunningApp>,
    foreground: Option<SharedString>,
    backstack: Vec<SharedString>,
    version: u64,
    next_id: u64,
    listeners: Vec<(u64, Listener)>,
}

/// Runtime-safe Windows Phone app installation, foreground/suspend, and backstack manager.
#[derive(Clone)]
pub struct AppLifecycle {
    inner: Rc<RefCell<AppLifecycleInner>>,
}

impl Default for AppLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

impl AppLifecycle {
    /// Creates an [`AppLifecycle`] seeded with [`builtin_manifests`].
    pub fn new() -> Self {
        Self::from_manifests(builtin_manifests())
    }

    /// Creates an [`AppLifecycle`] from an explicit manifest catalog.
    pub fn from_manifests(manifests: Vec<AppManifest>) -> Self {
        let mut installed = HashSet::new();
        for m in &manifests {
            if m.preinstalled || m.category == AppCategory::System {
                installed.insert(m.id.to_string());
            }
        }
        Self {
            inner: Rc::new(RefCell::new(AppLifecycleInner {
                catalog: manifests,
                installed,
                new_apps: Vec::new(),
                running: Vec::new(),
                foreground: None,
                backstack: Vec::new(),
                version: 0,
                next_id: 1,
                listeners: Vec::new(),
            })),
        }
    }

    /// Returns all known application manifests in catalog order.
    pub fn manifests(&self) -> Vec<AppManifest> {
        self.inner.borrow().catalog.clone()
    }

    /// Dynamically registers an additional application manifest into this lifecycle catalog.
    ///
    /// If an application with `manifest.id` already exists in the catalog, this is a no-op.
    pub fn register_manifest(&self, manifest: AppManifest) {
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            if inner.catalog.iter().any(|m| m.id == manifest.id) {
                return;
            }
            if manifest.preinstalled || manifest.category == AppCategory::System {
                inner.installed.insert(manifest.id.to_string());
            }
            inner.catalog.push(manifest);
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
    }

    /// Looks up an application manifest by `id`.
    pub fn manifest(&self, id: &str) -> Option<AppManifest> {
        self.inner
            .borrow()
            .catalog
            .iter()
            .find(|m| m.id.as_ref() == id)
            .cloned()
    }

    /// Returns all currently installed manifests sorted alphabetically by name.
    pub fn installed(&self) -> Vec<AppManifest> {
        let inner = self.inner.borrow();
        let mut list: Vec<AppManifest> = inner
            .catalog
            .iter()
            .filter(|m| inner.installed.contains(m.id.as_ref()))
            .cloned()
            .collect();
        list.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        });
        list
    }

    /// Returns `true` if app `id` is currently installed.
    pub fn is_installed(&self, id: &str) -> bool {
        self.inner.borrow().installed.contains(id)
    }

    /// Returns ids of recently installed apps that have not yet been launched.
    pub fn new_apps(&self) -> Vec<SharedString> {
        self.inner.borrow().new_apps.clone()
    }

    /// Returns all running or suspended app instances (most-recently-used last).
    pub fn running(&self) -> Vec<RunningApp> {
        self.inner.borrow().running.clone()
    }

    /// Returns the active backstack chain of app ids from Start to foreground.
    pub fn backstack(&self) -> Vec<SharedString> {
        self.inner.borrow().backstack.clone()
    }

    /// Returns the active foreground [`RunningApp`], or `None` when on Start Screen.
    pub fn foreground(&self) -> Option<RunningApp> {
        let inner = self.inner.borrow();
        let fg = inner.foreground.as_deref()?;
        inner.running.iter().find(|r| r.id.as_ref() == fg).cloned()
    }

    /// Returns the active foreground app id, or `None` when on Start Screen.
    pub fn foreground_id(&self) -> Option<SharedString> {
        self.inner.borrow().foreground.clone()
    }

    /// Installs an app from the catalog (`Ok(true)` if newly installed, `Ok(false)` if already installed).
    pub fn install(&self, id: &str) -> Result<bool, SharedString> {
        let (changed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let exists = inner.catalog.iter().any(|m| m.id.as_ref() == id);
            if !exists {
                return Err(format!("unknown app `{id}`").into());
            }
            if inner.installed.contains(id) {
                return Ok(false);
            }
            inner.installed.insert(id.to_owned());
            if !inner.new_apps.iter().any(|x| x.as_ref() == id) {
                inner.new_apps.push(id.to_owned().into());
            }
            inner.version = inner.version.wrapping_add(1);
            (true, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        Ok(changed)
    }

    /// Uninstalls a removable non-system app, closing any running instance.
    pub fn uninstall(&self, id: &str) -> Result<bool, SharedString> {
        let (changed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let manifest = inner
                .catalog
                .iter()
                .find(|m| m.id.as_ref() == id)
                .cloned()
                .ok_or_else(|| SharedString::from(format!("unknown app `{id}`")))?;
            if manifest.category == AppCategory::System || !manifest.removable {
                return Err(format!("`{}` cannot be uninstalled", manifest.name).into());
            }
            if !inner.installed.remove(id) {
                return Ok(false);
            }
            inner.new_apps.retain(|x| x.as_ref() != id);
            Self::close_inner(&mut inner, id);
            inner.version = inner.version.wrapping_add(1);
            (true, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        Ok(changed)
    }

    /// Launches (or resumes to foreground) an installed app with optional `args`.
    pub fn launch(&self, id: &str, args: Option<SharedString>) -> Result<RunningApp, SharedString> {
        let (app, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let manifest = inner
                .catalog
                .iter()
                .find(|m| m.id.as_ref() == id)
                .cloned()
                .ok_or_else(|| SharedString::from(format!("unknown app `{id}`")))?;
            if !inner.installed.contains(id) {
                return Err(format!("`{}` is not installed", manifest.name).into());
            }

            inner.new_apps.retain(|x| x.as_ref() != id);
            let prev_fg = inner.foreground.clone();

            for r in &mut inner.running {
                if Some(&r.id) == prev_fg.as_ref() && r.id.as_ref() != id {
                    r.state = AppState::Suspended;
                    r.active = false;
                }
            }

            let app = if let Some(pos) = inner.running.iter().position(|r| r.id.as_ref() == id) {
                let mut existing = inner.running.remove(pos);
                existing.state = AppState::Running;
                existing.active = true;
                if args.is_some() {
                    existing.args = args;
                }
                if prev_fg.as_deref() != Some(id) {
                    existing.opener = prev_fg.clone();
                }
                inner.running.push(existing.clone());
                existing
            } else {
                let created = RunningApp {
                    id: manifest.id.clone(),
                    name: manifest.name.clone(),
                    icon: manifest.icon,
                    accent: manifest.accent,
                    state: AppState::Running,
                    args,
                    opener: prev_fg.clone(),
                    fullscreen: manifest.fullscreen,
                    active: true,
                };
                inner.running.push(created.clone());
                while inner.running.len() > MAX_RUNNING_APPS {
                    if let Some(evict_idx) = inner.running.iter().position(|r| r.id.as_ref() != id)
                    {
                        let evicted = inner.running.remove(evict_idx);
                        inner.backstack.retain(|b| b != &evicted.id);
                    } else {
                        break;
                    }
                }
                created
            };

            inner.foreground = Some(manifest.id.clone());
            if inner.backstack.last() != Some(&manifest.id) {
                inner.backstack.retain(|b| b != &manifest.id);
                inner.backstack.push(manifest.id);
            }
            inner.version = inner.version.wrapping_add(1);
            (app, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        Ok(app)
    }

    /// Suspends the running app `id` (moving away from foreground if it was active).
    pub fn suspend(&self, id: &str) -> bool {
        let (changed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let Some(app) = inner.running.iter_mut().find(|r| r.id.as_ref() == id) else {
                return false;
            };
            app.state = AppState::Suspended;
            app.active = false;
            if inner.foreground.as_deref() == Some(id) {
                inner.foreground = None;
            }
            inner.version = inner.version.wrapping_add(1);
            (true, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        changed
    }

    /// Resumes an already-running or suspended app to the foreground.
    pub fn resume(&self, id: &str) -> bool {
        self.switch_to(id).is_ok()
    }

    /// Switches focus to an already-running/suspended app (used by Task Switcher).
    pub fn switch_to(&self, id: &str) -> Result<RunningApp, SharedString> {
        let (app, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let Some(pos) = inner.running.iter().position(|r| r.id.as_ref() == id) else {
                return Err(format!("app `{id}` is not running").into());
            };
            for r in &mut inner.running {
                if r.id.as_ref() != id && r.active {
                    r.state = AppState::Suspended;
                    r.active = false;
                }
            }
            let mut app = inner.running.remove(pos);
            app.state = AppState::Running;
            app.active = true;
            inner.running.push(app.clone());
            inner.foreground = Some(app.id.clone());
            inner.backstack = vec![app.id.clone()];
            inner.version = inner.version.wrapping_add(1);
            (app, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        Ok(app)
    }

    /// Closes a running app instance and returns to its opener or Start Screen if foreground.
    pub fn close(&self, id: &str) -> bool {
        let (closed, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let closed = Self::close_inner(&mut inner, id);
            if closed {
                inner.version = inner.version.wrapping_add(1);
                (true, Self::listeners_snapshot(&inner))
            } else {
                (false, Vec::new())
            }
        };
        Self::notify_all(listeners);
        closed
    }

    fn close_inner(inner: &mut AppLifecycleInner, id: &str) -> bool {
        let Some(pos) = inner.running.iter().position(|r| r.id.as_ref() == id) else {
            return false;
        };
        let removed = inner.running.remove(pos);
        let was_fg = inner.foreground.as_deref() == Some(id);
        inner.backstack.retain(|b| b.as_ref() != id);
        if was_fg {
            let next_id = inner.backstack.last().cloned().or_else(|| {
                removed
                    .opener
                    .filter(|op| inner.running.iter().any(|r| r.id == *op))
            });
            if let Some(target_id) = next_id {
                if let Some(target) = inner.running.iter_mut().find(|r| r.id == target_id) {
                    target.state = AppState::Running;
                    target.active = true;
                }
                inner.foreground = Some(target_id);
            } else {
                inner.foreground = None;
            }
        }
        true
    }

    /// Returns to the Start Screen while keeping active apps suspended in the Task Switcher.
    pub fn go_home(&self) {
        let listeners = {
            let mut inner = self.inner.borrow_mut();
            if inner.foreground.is_none() && inner.backstack.is_empty() {
                return;
            }
            for r in &mut inner.running {
                if r.active {
                    r.state = AppState::Suspended;
                    r.active = false;
                }
            }
            inner.foreground = None;
            inner.backstack.clear();
            inner.version = inner.version.wrapping_add(1);
            Self::listeners_snapshot(&inner)
        };
        Self::notify_all(listeners);
    }

    /// Pops the foreground app along the Windows Phone opener backstack.
    ///
    /// Returns `true` when an active app was closed/popped, or `false` when already at Start.
    pub fn go_back(&self) -> bool {
        let (handled, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let Some(fg_id) = inner.foreground.clone() else {
                return false;
            };
            Self::close_inner(&mut inner, &fg_id);
            inner.version = inner.version.wrapping_add(1);
            (true, Self::listeners_snapshot(&inner))
        };
        Self::notify_all(listeners);
        handled
    }

    /// Monotonic revision counter incremented on every lifecycle change.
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

    fn listeners_snapshot(inner: &AppLifecycleInner) -> Vec<Listener> {
        inner.listeners.iter().map(|(_, cb)| cb.clone()).collect()
    }

    fn notify_all(listeners: Vec<Listener>) {
        for cb in listeners {
            cb();
        }
    }
}
