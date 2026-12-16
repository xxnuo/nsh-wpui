//! Built-in Windows Phone 8.1 application manifest catalog and metadata.

use nsh_core::prelude::*;

use crate::{foundation::icons::IconName, theme::WpAccent, ui::shells::StartTileSize};

/// Application category within the Windows Phone app ecosystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum AppCategory {
    /// Core operating system hub or service (`System` apps cannot be uninstalled).
    System,
    /// Standard user-facing application.
    #[default]
    App,
    /// Xbox or Metro game title.
    Game,
}

/// Complete manifest metadata for a Windows Phone 8.1 application.
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct AppManifest {
    /// Unique application identifier (e.g. `"settings"`, `"people"`, `"camera"`).
    pub id: SharedString,
    /// Human-readable display name shown in App List, Start tiles, and Store.
    pub name: SharedString,
    /// Primary monochrome Windows Phone icon.
    pub icon: IconName,
    /// Optional WP8 accent override for this app's Live Tile and splash header.
    #[prop(skip_none)]
    pub accent: Option<WpAccent>,
    /// Application category (`system`, `app`, `game`).
    #[prop(default)]
    pub category: AppCategory,
    /// Whether the app ships preinstalled on the device.
    #[prop(default = true)]
    pub preinstalled: bool,
    /// Whether the user can uninstall this app from the App List or Store.
    #[prop(default)]
    pub removable: bool,
    /// Default Live Tile footprint when pinned initially, or `None` if unpinned by default.
    #[prop(skip_none)]
    pub default_tile_size: Option<StartTileSize>,
    /// Ordering index on the initial Start Screen layout (`0`-based).
    #[prop(default)]
    pub tile_order: u32,
    /// File extensions or MIME patterns handled by this app (e.g. `".wdoc"`, `"image/*"`).
    #[prop(default)]
    pub handles: Vec<SharedString>,
    /// Whether this app appears in the system [`SharePicker`](crate::ui::contract_pickers) target list.
    #[prop(default)]
    pub share_target: bool,
    /// Whether this app prefers fullscreen presentation (hiding chrome when launched).
    #[prop(default)]
    pub fullscreen: bool,
    /// Publisher name shown in Store and About cards.
    #[prop(default)]
    pub publisher: SharedString,
    /// Semantic version string.
    #[prop(default)]
    pub version: SharedString,
    /// Formatted package footprint label (e.g. `"4.1 MB"`).
    #[prop(default)]
    pub size_label: SharedString,
    /// Store / App List summary description.
    #[prop(default)]
    pub description: SharedString,
    /// Average Store star rating (`0.0..=5.0`).
    #[prop(default)]
    pub rating: f32,
    /// Search keywords matched by Store, App List, and Cortana.
    #[prop(default)]
    pub keywords: Vec<SharedString>,
}

impl AppManifest {
    /// Creates a new [`AppManifest`] with sensible WP8.1 defaults.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon,
            accent: None,
            category: AppCategory::App,
            preinstalled: true,
            removable: false,
            default_tile_size: None,
            tile_order: 99,
            handles: Vec::new(),
            share_target: false,
            fullscreen: false,
            publisher: "Microsoft Corporation".into(),
            version: "8.10.14219".into(),
            size_label: "2.0 MB".into(),
            description: SharedString::default(),
            rating: 4.5,
            keywords: Vec::new(),
        }
    }

    /// Sets the app category (`System`, `App`, `Game`).
    pub fn category(mut self, category: AppCategory) -> Self {
        self.category = category;
        self
    }

    /// Sets whether the app ships preinstalled.
    pub fn preinstalled(mut self, preinstalled: bool) -> Self {
        self.preinstalled = preinstalled;
        self
    }

    /// Sets whether the app can be uninstalled.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Sets the optional WP8 accent override.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Sets the default Start Screen tile size and order.
    pub fn default_tile(mut self, size: StartTileSize, order: u32) -> Self {
        self.default_tile_size = Some(size);
        self.tile_order = order;
        self
    }

    /// Sets the supported file extensions / MIME patterns.
    pub fn handles<I, S>(mut self, handles: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.handles = handles.into_iter().map(Into::into).collect();
        self
    }

    /// Marks this app as a system share contract target.
    pub fn share_target(mut self, share_target: bool) -> Self {
        self.share_target = share_target;
        self
    }

    /// Marks this app as preferring fullscreen presentation.
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Sets the publisher name.
    pub fn publisher(mut self, publisher: impl Into<SharedString>) -> Self {
        self.publisher = publisher.into();
        self
    }

    /// Sets the formatted package size label.
    pub fn size_label(mut self, size_label: impl Into<SharedString>) -> Self {
        self.size_label = size_label.into();
        self
    }

    /// Sets the app description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets the Store rating (`0.0..=5.0`).
    pub fn rating(mut self, rating: f32) -> Self {
        self.rating = rating;
        self
    }

    /// Sets search keywords.
    pub fn keywords<I, S>(mut self, keywords: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Returns `true` if `query` matches the app's `id`, `name`, `description`, or `keywords`.
    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.id.to_lowercase().contains(&q)
            || self.name.to_lowercase().contains(&q)
            || self.description.to_lowercase().contains(&q)
            || self
                .keywords
                .iter()
                .any(|kw| kw.to_lowercase().contains(&q))
    }

    /// Returns `true` if this app declares support for a file extension or MIME type.
    pub fn handles_target(&self, target: &str) -> bool {
        let target_lower = target.trim().to_lowercase();
        if target_lower.is_empty() {
            return false;
        }
        self.handles.iter().any(|pattern| {
            let p = pattern.to_lowercase();
            if let Some(prefix) = p.strip_suffix("/*") {
                target_lower.starts_with(prefix)
            } else if p.starts_with('.') {
                target_lower.ends_with(&p)
            } else {
                target_lower == p
            }
        })
    }
}

/// Returns the complete catalog of all 21 built-in Windows Phone 8.1 apps plus
/// the Cortana quick-launch entry (`22` manifests total).
pub fn builtin_manifests() -> Vec<AppManifest> {
    vec![
        AppManifest::new("phone", "Phone", IconName::Phone)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 1)
            .size_label("4.2 MB")
            .rating(4.6)
            .description("Call history, speed dial, and keypad with T9 contact matching.")
            .keywords(["call", "dialer", "keypad", "history", "speed dial"]),
        AppManifest::new("messaging", "Messaging", IconName::Message)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 2)
            .share_target(true)
            .size_label("6.0 MB")
            .rating(4.4)
            .description("Text conversations with your contacts, emoji, and photo attachments.")
            .keywords(["sms", "text", "messages", "chat", "mms"]),
        AppManifest::new("outlook", "Outlook Mail", IconName::Mail)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 3)
            .share_target(true)
            .size_label("9.0 MB")
            .rating(4.4)
            .description("Your Outlook.com mailbox: read, reply, forward, flag, and send email.")
            .keywords(["mail", "email", "outlook", "hotmail", "inbox"]),
        AppManifest::new("people", "People", IconName::People)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Wide, 4)
            .handles([".vcf", "text/vcard", "text/x-vcard"])
            .size_label("5.4 MB")
            .rating(4.5)
            .description("All your contacts in one place. Call, text, email, and group rooms.")
            .keywords(["contacts", "address book", "people", "vcard", "rooms"]),
        AppManifest::new("calendar", "Calendar", IconName::Calendar)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 5)
            .handles([".ics", "text/calendar"])
            .size_label("6.0 MB")
            .rating(4.3)
            .description("Keep track of appointments, birthdays, and reminders across day, week, month, and agenda views.")
            .keywords(["calendar", "events", "appointments", "agenda", "reminders", "ics"]),
        AppManifest::new("photos", "Photos", IconName::Image)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Wide, 6)
            .handles(["image/*", ".jpg", ".jpeg", ".png", ".gif", ".webp"])
            .share_target(true)
            .size_label("7.2 MB")
            .rating(4.5)
            .description("Camera roll, albums, favorites, and lock/start screen wallpaper selection.")
            .keywords(["pictures", "gallery", "camera roll", "album", "wallpaper"]),
        AppManifest::new("camera", "Lumia Camera", IconName::Camera)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Small, 7)
            .fullscreen(true)
            .size_label("8.5 MB")
            .rating(4.7)
            .description("Take photos and record video with Lumia Pro arc dials, lenses, timer, and grid lines.")
            .keywords(["photo", "video", "picture", "selfie", "lens", "lumia"]),
        AppManifest::new("store", "Store", IconName::Download)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Small, 8)
            .size_label("6.3 MB")
            .rating(4.1)
            .description("Discover, install, update, and manage apps and games for your Windows Phone.")
            .keywords(["apps", "games", "download", "install", "marketplace", "updates"]),
        AppManifest::new("ie", "Internet Explorer", IconName::Globe)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Small, 9)
            .handles(["text/html", ".html", ".htm"])
            .share_target(true)
            .size_label("10.2 MB")
            .rating(4.3)
            .description("Browse the web with bottom address bar, tab switcher, favorites, and Reading View.")
            .keywords(["browser", "web", "internet", "explorer", "ie", "bing"]),
        AppManifest::new("music", "Music+Video", IconName::Music)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 10)
            .handles(["audio/*", "video/*", ".mp3", ".wav", ".mp4"])
            .size_label("8.0 MB")
            .rating(4.4)
            .description("Zune Music+Video collection, now playing, playlists, and video playback.")
            .keywords(["zune", "xbox music", "songs", "mp3", "player", "playlist", "video"]),
        AppManifest::new("weather", "Weather", IconName::Sun)
            .category(AppCategory::App)
            .removable(true)
            .default_tile(StartTileSize::Wide, 11)
            .size_label("8.0 MB")
            .rating(4.5)
            .description("Current conditions, hourly trends, and 7-day forecasts for your favorite cities.")
            .keywords(["weather", "forecast", "msn", "temperature", "rain", "sun"]),
        AppManifest::new("cortana", "Cortana", IconName::Mic)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 12)
            .size_label("9.8 MB")
            .rating(4.6)
            .description("Your personal assistant. Ask Cortana about weather, reminders, math, or launching apps.")
            .keywords(["assistant", "search", "bing", "voice", "reminders", "ask", "cortana"]),
        AppManifest::new("maps", "Maps", IconName::Map)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Medium, 14)
            .size_label("14.0 MB")
            .rating(4.4)
            .description("Maps with pushpins, aerial and transit layers, and route previews.")
            .keywords(["map", "directions", "navigation", "location", "here", "gps"]),
        AppManifest::new("games", "Xbox Games", IconName::Sparkles)
            .category(AppCategory::Game)
            .accent(WpAccent::Green)
            .removable(true)
            .default_tile(StartTileSize::Medium, 15)
            .size_label("6.5 MB")
            .rating(4.6)
            .description("Xbox Gamerscore card, achievements, game collection, and Metro mini-games.")
            .keywords(["xbox", "games", "achievements", "gamerscore", "puzzle"]),
        AppManifest::new("office", "Office & OneNote", IconName::Book)
            .category(AppCategory::App)
            .accent(WpAccent::Orange)
            .removable(true)
            .default_tile(StartTileSize::Small, 17)
            .handles([".wdoc", ".wxls", ".one", ".txt", ".md", "text/plain", "application/x-wp-document", "application/x-wp-spreadsheet", "application/x-wp-note"])
            .size_label("24.0 MB")
            .rating(4.3)
            .description("Office Mobile: view and edit Word documents, Excel spreadsheets, and OneNote ink notebooks.")
            .keywords(["word", "excel", "office", "onenote", "documents", "spreadsheet", "ink"]),
        AppManifest::new("alarms", "Alarms", IconName::Clock)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Small, 18)
            .size_label("2.4 MB")
            .rating(4.4)
            .description("Alarms, countdown timer, stopwatch with laps, and world clock.")
            .keywords(["alarm", "clock", "timer", "stopwatch", "wake", "world clock"]),
        AppManifest::new("settings", "Settings", IconName::Settings)
            .category(AppCategory::System)
            .default_tile(StartTileSize::Small, 19)
            .size_label("4.1 MB")
            .rating(4.5)
            .description("Personalize theme, accent color, lock screen, ringtones, connectivity, display, and about.")
            .keywords(["settings", "options", "preferences", "theme", "accent", "wifi", "bluetooth", "lock", "battery", "storage", "about"]),
        AppManifest::new("radio", "FM Radio", IconName::Volume)
            .category(AppCategory::App)
            .size_label("3.0 MB")
            .rating(4.2)
            .description("Tune into 87.5-108.0 MHz FM stations with preset bookmarks and speaker toggle.")
            .keywords(["radio", "fm", "music", "stations", "tuner"]),
        AppManifest::new("files", "Files", IconName::Folder)
            .category(AppCategory::System)
            .size_label("3.0 MB")
            .rating(4.4)
            .description("Browse, organize, rename, copy, move, and share files in phone storage.")
            .keywords(["file manager", "explorer", "folders", "documents", "downloads", "vfs"]),
        AppManifest::new("storage", "Storage Sense", IconName::Database)
            .category(AppCategory::System)
            .size_label("1.2 MB")
            .rating(4.1)
            .description("Inspect phone storage usage by category and clean temporary files.")
            .keywords(["storage", "space", "cleanup", "disk", "memory"]),
        AppManifest::new("battery", "Battery Saver", IconName::Battery)
            .category(AppCategory::System)
            .size_label("1.1 MB")
            .rating(4.2)
            .description("Check battery percentage, estimated runtime, Battery Saver toggle, and per-app usage.")
            .keywords(["battery", "power", "energy", "saver"]),
        AppManifest::new("calculator", "Calculator", IconName::Grid)
            .category(AppCategory::App)
            .removable(true)
            .size_label("1.0 MB")
            .rating(4.5)
            .description("Standard and scientific Windows Phone calculator.")
            .keywords(["math", "calc", "scientific", "arithmetic"]),
    ]
}
