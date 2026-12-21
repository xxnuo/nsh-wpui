//! System settings state, persistence, theme synchronization, and change listeners.

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use nsh_core::prelude::*;
use serde_json::{Map, Value as JsonValue};

use crate::theme::{Theme, ThemeMode, WpAccent};

type Listener = Rc<dyn Fn()>;
type FeedbackHook = Rc<dyn Fn(bool, bool)>;

/// Complete Windows Phone system settings snapshot.
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SettingsData {
    /// Active theme polarity (`"dark"` OLED or `"light"`).
    #[prop(default)]
    pub theme: ThemeMode,
    /// Active WP8 accent preset (`"cyan"` by default).
    #[prop(default)]
    pub accent: WpAccent,
    /// Start Screen tile density (`true` = 6 small columns, `false` = 4 small columns).
    #[prop(default = true)]
    pub more_tiles: bool,
    /// Optional VFS file path or preset name used for the Windows Phone Start parallax wallpaper.
    #[prop(skip_none)]
    pub start_background: Option<SharedString>,
    /// Lock Screen wallpaper source (`"bing"`, `"accent"`, or a VFS path).
    #[prop(default = "bing".into())]
    pub lock_wallpaper: SharedString,
    /// Optional numeric Lock Screen PIN (`None` disables PIN prompt).
    #[prop(skip_none)]
    pub lock_pin: Option<SharedString>,
    /// Inactivity timeout before auto-lock in milliseconds (`0` disables auto-lock).
    #[prop(default = 120_000)]
    pub auto_lock_ms: u32,
    /// Whether Kid's Corner is enabled on the Lock Screen.
    #[prop(default)]
    pub kids_corner: bool,
    /// Uses 24-hour clock formatting when `true`.
    #[prop(default = true)]
    pub h24: bool,
    /// Measurement system (`"metric"` or `"imperial"`).
    #[prop(default = "metric".into())]
    pub units: SharedString,
    /// Wi-Fi radio enabled state.
    #[prop(default = true)]
    pub wifi: bool,
    /// Bluetooth radio enabled state.
    #[prop(default)]
    pub bluetooth: bool,
    /// Airplane mode toggle (suppresses cellular and Wi-Fi radios when active).
    #[prop(default)]
    pub airplane: bool,
    /// Cellular data connection toggle.
    #[prop(default = true)]
    pub cellular: bool,
    /// Location services toggle.
    #[prop(default = true)]
    pub location: bool,
    /// Battery Saver power-conserving mode toggle.
    #[prop(default)]
    pub battery_saver: bool,
    /// Quiet Hours do-not-disturb toggle.
    #[prop(default)]
    pub quiet_hours: bool,
    /// Driving Mode toggle.
    #[prop(default)]
    pub driving_mode: bool,
    /// Screen orientation rotation lock toggle.
    #[prop(default = true)]
    pub rotation_lock: bool,
    /// Screen brightness multiplier (`0.3..=1.0`).
    #[prop(default = 1.0)]
    pub brightness: f32,
    /// Ringer + notifications volume (`0..=30`).
    #[prop(default = 18)]
    pub ringer_volume: u32,
    /// Media + apps volume (`0..=30`).
    #[prop(default = 20)]
    pub media_volume: u32,
    /// Vibration feedback toggle.
    #[prop(default = true)]
    pub vibrate: bool,
    /// System UI and notification sound effects toggle.
    #[prop(default = true)]
    pub sounds: bool,
    /// Selected ringtone display name or VFS path.
    #[prop(default = "Nokia Tune".into())]
    pub ringtone: SharedString,
    /// Selected notification alert sound name.
    #[prop(default = "Xylophone".into())]
    pub notification_sound: SharedString,
    /// Device owner display name (configured in OOBE or Settings).
    #[prop(default = "Lumia owner".into())]
    pub owner_name: SharedString,
    /// Friendly device name shown in About / Bluetooth.
    #[prop(default = "My Lumia".into())]
    pub device_name: SharedString,
    /// Whether the first-boot OOBE wizard should be shown.
    #[prop(default = true)]
    pub first_run: bool,
    /// One-Handed Reachability viewport shift toggle.
    #[prop(default)]
    pub one_handed: bool,
    /// Quick-action toggle identifiers displayed in Action Center.
    #[prop(default = default_quick_actions())]
    pub quick_actions: Vec<SharedString>,
}

fn default_quick_actions() -> Vec<SharedString> {
    vec![
        "wifi".into(),
        "bluetooth".into(),
        "airplane".into(),
        "rotation_lock".into(),
    ]
}

impl Default for SettingsData {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            accent: WpAccent::Cyan,
            more_tiles: true,
            start_background: None,
            lock_wallpaper: "bing".into(),
            lock_pin: None,
            auto_lock_ms: 120_000,
            kids_corner: false,
            h24: true,
            units: "metric".into(),
            wifi: true,
            bluetooth: false,
            airplane: false,
            cellular: true,
            location: true,
            battery_saver: false,
            quiet_hours: false,
            driving_mode: false,
            rotation_lock: true,
            brightness: 1.0,
            ringer_volume: 18,
            media_volume: 20,
            vibrate: true,
            sounds: true,
            ringtone: "Nokia Tune".into(),
            notification_sound: "Xylophone".into(),
            owner_name: "Lumia owner".into(),
            device_name: "My Lumia".into(),
            first_run: true,
            one_handed: false,
            quick_actions: default_quick_actions(),
        }
    }
}

/// Parses a `ThemeMode` from `"dark"` or `"light"` (case-insensitive).
pub fn parse_theme_mode(raw: &str) -> Option<ThemeMode> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "dark" => Some(ThemeMode::Dark),
        "light" => Some(ThemeMode::Light),
        _ => None,
    }
}

/// Parses one of the 20 official [`WpAccent`] presets by name (case-insensitive).
pub fn parse_wp_accent(raw: &str) -> Option<WpAccent> {
    let needle = raw.trim().to_ascii_lowercase();
    WpAccent::ALL
        .iter()
        .copied()
        .find(|accent| accent.name() == needle)
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_optional_string(raw: &str) -> Option<SharedString> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("null")
        || trimmed.eq_ignore_ascii_case("none")
    {
        None
    } else if let Ok(JsonValue::String(s)) = serde_json::from_str::<JsonValue>(trimmed) {
        if s.is_empty() { None } else { Some(s.into()) }
    } else {
        Some(trimmed.to_owned().into())
    }
}

fn parse_string_value(raw: &str) -> SharedString {
    let trimmed = raw.trim();
    if let Ok(JsonValue::String(s)) = serde_json::from_str::<JsonValue>(trimmed) {
        s.into()
    } else {
        trimmed.to_owned().into()
    }
}

fn parse_string_list(raw: &str) -> Result<Vec<SharedString>, SharedString> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    if trimmed.starts_with('[') {
        let items: Vec<String> = serde_json::from_str(trimmed)
            .map_err(|e| SharedString::from(format!("invalid string array: {e}")))?;
        return Ok(items.into_iter().map(Into::into).collect());
    }
    Ok(trimmed
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| SharedString::from(s.to_owned()))
        .collect())
}

impl SettingsData {
    fn to_json_value(&self) -> JsonValue {
        let mut map = Map::new();
        map.insert(
            "theme".into(),
            JsonValue::String(match self.theme {
                ThemeMode::Dark => "dark".into(),
                ThemeMode::Light => "light".into(),
            }),
        );
        map.insert(
            "accent".into(),
            JsonValue::String(self.accent.name().into()),
        );
        map.insert("more_tiles".into(), JsonValue::Bool(self.more_tiles));
        map.insert(
            "start_background".into(),
            match &self.start_background {
                Some(s) => JsonValue::String(s.to_string()),
                None => JsonValue::Null,
            },
        );
        map.insert(
            "lock_wallpaper".into(),
            JsonValue::String(self.lock_wallpaper.to_string()),
        );
        map.insert(
            "lock_pin".into(),
            match &self.lock_pin {
                Some(s) => JsonValue::String(s.to_string()),
                None => JsonValue::Null,
            },
        );
        map.insert("auto_lock_ms".into(), JsonValue::from(self.auto_lock_ms));
        map.insert("kids_corner".into(), JsonValue::Bool(self.kids_corner));
        map.insert("h24".into(), JsonValue::Bool(self.h24));
        map.insert("units".into(), JsonValue::String(self.units.to_string()));
        map.insert("wifi".into(), JsonValue::Bool(self.wifi));
        map.insert("bluetooth".into(), JsonValue::Bool(self.bluetooth));
        map.insert("airplane".into(), JsonValue::Bool(self.airplane));
        map.insert("cellular".into(), JsonValue::Bool(self.cellular));
        map.insert("location".into(), JsonValue::Bool(self.location));
        map.insert("battery_saver".into(), JsonValue::Bool(self.battery_saver));
        map.insert("quiet_hours".into(), JsonValue::Bool(self.quiet_hours));
        map.insert("driving_mode".into(), JsonValue::Bool(self.driving_mode));
        map.insert("rotation_lock".into(), JsonValue::Bool(self.rotation_lock));
        map.insert("brightness".into(), JsonValue::from(self.brightness));
        map.insert("ringer_volume".into(), JsonValue::from(self.ringer_volume));
        map.insert("media_volume".into(), JsonValue::from(self.media_volume));
        map.insert("vibrate".into(), JsonValue::Bool(self.vibrate));
        map.insert("sounds".into(), JsonValue::Bool(self.sounds));
        map.insert(
            "ringtone".into(),
            JsonValue::String(self.ringtone.to_string()),
        );
        map.insert(
            "notification_sound".into(),
            JsonValue::String(self.notification_sound.to_string()),
        );
        map.insert(
            "owner_name".into(),
            JsonValue::String(self.owner_name.to_string()),
        );
        map.insert(
            "device_name".into(),
            JsonValue::String(self.device_name.to_string()),
        );
        map.insert("first_run".into(), JsonValue::Bool(self.first_run));
        map.insert("one_handed".into(), JsonValue::Bool(self.one_handed));
        map.insert(
            "quick_actions".into(),
            JsonValue::Array(
                self.quick_actions
                    .iter()
                    .map(|q| JsonValue::String(q.to_string()))
                    .collect(),
            ),
        );
        JsonValue::Object(map)
    }

    fn apply_json_object(&mut self, obj: &Map<String, JsonValue>) {
        for (k, v) in obj {
            let encoded = match v {
                JsonValue::String(s) => s.clone(),
                JsonValue::Bool(b) => b.to_string(),
                JsonValue::Number(n) => n.to_string(),
                JsonValue::Null => "null".into(),
                JsonValue::Array(_) => v.to_string(),
                JsonValue::Object(_) => continue,
            };
            let _ = self.set_field_str(k, &encoded);
        }
    }

    /// Reads a setting value by snake_case or camelCase key as a string/JSON representation.
    pub fn get_field_str(&self, key: &str) -> Option<SharedString> {
        let value = match canonical_key(key)? {
            "theme" => match self.theme {
                ThemeMode::Dark => "dark".into(),
                ThemeMode::Light => "light".into(),
            },
            "accent" => self.accent.name().into(),
            "more_tiles" => bool_str(self.more_tiles),
            "start_background" => self.start_background.clone().unwrap_or_default(),
            "lock_wallpaper" => self.lock_wallpaper.clone(),
            "lock_pin" => self.lock_pin.clone().unwrap_or_default(),
            "auto_lock_ms" => self.auto_lock_ms.to_string().into(),
            "kids_corner" => bool_str(self.kids_corner),
            "h24" => bool_str(self.h24),
            "units" => self.units.clone(),
            "wifi" => bool_str(self.wifi),
            "bluetooth" => bool_str(self.bluetooth),
            "airplane" => bool_str(self.airplane),
            "cellular" => bool_str(self.cellular),
            "location" => bool_str(self.location),
            "battery_saver" => bool_str(self.battery_saver),
            "quiet_hours" => bool_str(self.quiet_hours),
            "driving_mode" => bool_str(self.driving_mode),
            "rotation_lock" => bool_str(self.rotation_lock),
            "brightness" => format!("{:.2}", self.brightness).into(),
            "ringer_volume" => self.ringer_volume.to_string().into(),
            "media_volume" => self.media_volume.to_string().into(),
            "vibrate" => bool_str(self.vibrate),
            "sounds" => bool_str(self.sounds),
            "ringtone" => self.ringtone.clone(),
            "notification_sound" => self.notification_sound.clone(),
            "owner_name" => self.owner_name.clone(),
            "device_name" => self.device_name.clone(),
            "first_run" => bool_str(self.first_run),
            "one_handed" => bool_str(self.one_handed),
            "quick_actions" => serde_json::to_string(
                &self
                    .quick_actions
                    .iter()
                    .map(|s| s.as_ref())
                    .collect::<Vec<_>>(),
            )
            .unwrap_or_else(|_| "[]".into())
            .into(),
            _ => return None,
        };
        Some(value)
    }

    /// Updates a single setting by snake_case or camelCase key.
    pub fn set_field_str(&mut self, key: &str, raw: &str) -> Result<(), SharedString> {
        let canonical = canonical_key(key)
            .ok_or_else(|| SharedString::from(format!("unknown setting key `{key}`")))?;
        match canonical {
            "theme" => {
                self.theme = parse_theme_mode(raw)
                    .ok_or_else(|| SharedString::from(format!("invalid theme `{raw}`")))?;
            }
            "accent" => {
                self.accent = parse_wp_accent(raw)
                    .ok_or_else(|| SharedString::from(format!("invalid accent `{raw}`")))?;
            }
            "more_tiles" => self.more_tiles = req_bool(key, raw)?,
            "start_background" => self.start_background = parse_optional_string(raw),
            "lock_wallpaper" => self.lock_wallpaper = parse_string_value(raw),
            "lock_pin" => self.lock_pin = parse_optional_string(raw),
            "auto_lock_ms" => {
                self.auto_lock_ms = raw
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| SharedString::from(format!("invalid u32 `{raw}`")))?;
            }
            "kids_corner" => self.kids_corner = req_bool(key, raw)?,
            "h24" => self.h24 = req_bool(key, raw)?,
            "units" => {
                let u = parse_string_value(raw).to_lowercase();
                if u != "metric" && u != "imperial" {
                    return Err(
                        format!("invalid units `{raw}` (expected metric or imperial)").into(),
                    );
                }
                self.units = u.into();
            }
            "wifi" => self.wifi = req_bool(key, raw)?,
            "bluetooth" => self.bluetooth = req_bool(key, raw)?,
            "airplane" => self.airplane = req_bool(key, raw)?,
            "cellular" => self.cellular = req_bool(key, raw)?,
            "location" => self.location = req_bool(key, raw)?,
            "battery_saver" => self.battery_saver = req_bool(key, raw)?,
            "quiet_hours" => self.quiet_hours = req_bool(key, raw)?,
            "driving_mode" => self.driving_mode = req_bool(key, raw)?,
            "rotation_lock" => self.rotation_lock = req_bool(key, raw)?,
            "brightness" => {
                let val = raw
                    .trim()
                    .parse::<f32>()
                    .map_err(|_| SharedString::from(format!("invalid brightness `{raw}`")))?;
                self.brightness = val.clamp(0.3, 1.0);
            }
            "ringer_volume" => {
                let val = raw
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| SharedString::from(format!("invalid volume `{raw}`")))?;
                self.ringer_volume = val.min(30);
            }
            "media_volume" => {
                let val = raw
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| SharedString::from(format!("invalid volume `{raw}`")))?;
                self.media_volume = val.min(30);
            }
            "vibrate" => self.vibrate = req_bool(key, raw)?,
            "sounds" => self.sounds = req_bool(key, raw)?,
            "ringtone" => self.ringtone = parse_string_value(raw),
            "notification_sound" => self.notification_sound = parse_string_value(raw),
            "owner_name" => self.owner_name = parse_string_value(raw),
            "device_name" => self.device_name = parse_string_value(raw),
            "first_run" => self.first_run = req_bool(key, raw)?,
            "one_handed" => self.one_handed = req_bool(key, raw)?,
            "quick_actions" => self.quick_actions = parse_string_list(raw)?,
            _ => return Err(format!("unknown setting key `{key}`").into()),
        }
        Ok(())
    }
}

fn bool_str(b: bool) -> SharedString {
    if b { "true".into() } else { "false".into() }
}

fn req_bool(key: &str, raw: &str) -> Result<bool, SharedString> {
    parse_bool(raw)
        .ok_or_else(|| SharedString::from(format!("invalid boolean for `{key}`: `{raw}`")))
}

fn canonical_key(key: &str) -> Option<&'static str> {
    match key.trim() {
        "theme" => Some("theme"),
        "accent" => Some("accent"),
        "more_tiles" | "moreTiles" => Some("more_tiles"),
        "start_background" | "startBackground" => Some("start_background"),
        "lock_wallpaper" | "lockWallpaper" => Some("lock_wallpaper"),
        "lock_pin" | "lockPin" => Some("lock_pin"),
        "auto_lock_ms" | "autoLockMs" | "autoLock" => Some("auto_lock_ms"),
        "kids_corner" | "kidsCorner" => Some("kids_corner"),
        "h24" => Some("h24"),
        "units" => Some("units"),
        "wifi" => Some("wifi"),
        "bluetooth" => Some("bluetooth"),
        "airplane" => Some("airplane"),
        "cellular" => Some("cellular"),
        "location" => Some("location"),
        "battery_saver" | "batterySaver" => Some("battery_saver"),
        "quiet_hours" | "quietHours" => Some("quiet_hours"),
        "driving_mode" | "drivingMode" => Some("driving_mode"),
        "rotation_lock" | "rotationLock" => Some("rotation_lock"),
        "brightness" => Some("brightness"),
        "ringer_volume" | "ringerVolume" => Some("ringer_volume"),
        "media_volume" | "mediaVolume" => Some("media_volume"),
        "vibrate" => Some("vibrate"),
        "sounds" => Some("sounds"),
        "ringtone" => Some("ringtone"),
        "notification_sound" | "notificationSound" => Some("notification_sound"),
        "owner_name" | "ownerName" => Some("owner_name"),
        "device_name" | "deviceName" => Some("device_name"),
        "first_run" | "firstRun" => Some("first_run"),
        "one_handed" | "oneHanded" => Some("one_handed"),
        "quick_actions" | "quickActions" => Some("quick_actions"),
        _ => None,
    }
}

struct SettingsStoreInner {
    data: SettingsData,
    version: u64,
    next_id: u64,
    listeners: Vec<(u64, Listener)>,
    persist_path: Option<PathBuf>,
    feedback_hook: Option<FeedbackHook>,
    pending_theme_sync: bool,
}

/// Runtime-safe, listener-notifying store for [`SettingsData`].
///
/// Uses `nsh_core::data_dir()` for optional JSON persistence (falling back to
/// in-memory storage when no native directory is active, such as in unit tests).
#[derive(Clone)]
pub struct SettingsStore {
    inner: Rc<RefCell<SettingsStoreInner>>,
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsStore {
    /// Creates a [`SettingsStore`] backed by `nsh_core::data_dir()` when available,
    /// or in-memory storage otherwise.
    pub fn new() -> Self {
        let persist_path = nsh_core::data_dir().map(|dir| dir.join("wpui-settings.json"));
        Self::from_persist_path(persist_path)
    }

    /// Creates an isolated in-memory [`SettingsStore`] that never reads or writes disk.
    pub fn in_memory() -> Self {
        Self::from_persist_path(None)
    }

    /// Creates a [`SettingsStore`] persisting JSON to `path` when `Some`.
    pub fn from_persist_path(persist_path: Option<PathBuf>) -> Self {
        let mut data = SettingsData::default();
        if let Some(path) = &persist_path
            && let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(JsonValue::Object(obj)) = serde_json::from_str::<JsonValue>(&raw)
        {
            data.apply_json_object(&obj);
        }
        let sounds = data.sounds;
        let vibrate = data.vibrate;
        crate::foundation::feedback::set_feedback_prefs(sounds, vibrate);
        Self {
            inner: Rc::new(RefCell::new(SettingsStoreInner {
                data,
                version: 0,
                next_id: 1,
                listeners: Vec::new(),
                persist_path,
                feedback_hook: Some(Rc::new(crate::foundation::feedback::set_feedback_prefs)),
                pending_theme_sync: false,
            })),
        }
    }

    /// Returns a cloned snapshot of all current settings.
    pub fn data(&self) -> SettingsData {
        self.inner.borrow().data.clone()
    }

    /// Reads the current [`SettingsData`] without cloning.
    pub fn with_data<R>(&self, f: impl FnOnce(&SettingsData) -> R) -> R {
        let inner = self.inner.borrow();
        f(&inner.data)
    }

    /// Mutates [`SettingsData`] in place, persists changes, syncs [`Theme`] / feedback,
    /// and notifies subscribers.
    pub fn update(&self, f: impl FnOnce(&mut SettingsData)) {
        let (changed_theme, changed_feedback, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let prev_theme = inner.data.theme;
            let prev_accent = inner.data.accent;
            let prev_sounds = inner.data.sounds;
            let prev_vibrate = inner.data.vibrate;

            f(&mut inner.data);
            inner.data.ringer_volume = inner.data.ringer_volume.min(30);
            inner.data.media_volume = inner.data.media_volume.min(30);
            inner.data.brightness = inner.data.brightness.clamp(0.3, 1.0);

            let changed_theme = (prev_theme != inner.data.theme
                || prev_accent != inner.data.accent)
                .then_some((inner.data.theme, inner.data.accent));
            let changed_feedback = (prev_sounds != inner.data.sounds
                || prev_vibrate != inner.data.vibrate)
                .then_some((
                    inner.data.sounds,
                    inner.data.vibrate,
                    inner.feedback_hook.clone(),
                ));

            inner.version = inner.version.wrapping_add(1);
            if changed_theme.is_some() && crate::kernel::is_runtime_deferred() {
                inner.pending_theme_sync = true;
            }
            Self::save_to_disk(&inner);
            let listeners: Vec<Listener> =
                inner.listeners.iter().map(|(_, cb)| cb.clone()).collect();
            (changed_theme, changed_feedback, listeners)
        };

        if let Some((mode, accent)) = changed_theme
            && !crate::kernel::is_runtime_deferred()
        {
            Theme::new(mode, accent).apply();
        }
        if let Some((sounds, vibrate, Some(hook))) = changed_feedback {
            hook(sounds, vibrate);
        }
        for cb in listeners {
            cb();
        }
    }

    /// Reads a setting value by snake_case or camelCase key as a string/JSON representation.
    pub fn get_string(&self, key: &str) -> Option<SharedString> {
        self.inner.borrow().data.get_field_str(key)
    }

    /// Sets a setting value by snake_case or camelCase key from string/JSON text.
    pub fn set_string(&self, key: &str, value: &str) -> Result<(), SharedString> {
        let mut parse_err: Option<SharedString> = None;
        let (changed_theme, changed_feedback, listeners) = {
            let mut inner = self.inner.borrow_mut();
            let prev_theme = inner.data.theme;
            let prev_accent = inner.data.accent;
            let prev_sounds = inner.data.sounds;
            let prev_vibrate = inner.data.vibrate;

            if let Err(err) = inner.data.set_field_str(key, value) {
                parse_err = Some(err);
                (None, None, Vec::new())
            } else {
                let changed_theme = (prev_theme != inner.data.theme
                    || prev_accent != inner.data.accent)
                    .then_some((inner.data.theme, inner.data.accent));
                let changed_feedback = (prev_sounds != inner.data.sounds
                    || prev_vibrate != inner.data.vibrate)
                    .then_some((
                        inner.data.sounds,
                        inner.data.vibrate,
                        inner.feedback_hook.clone(),
                    ));

                inner.version = inner.version.wrapping_add(1);
                if changed_theme.is_some() && crate::kernel::is_runtime_deferred() {
                    inner.pending_theme_sync = true;
                }
                Self::save_to_disk(&inner);
                let listeners: Vec<Listener> =
                    inner.listeners.iter().map(|(_, cb)| cb.clone()).collect();
                (changed_theme, changed_feedback, listeners)
            }
        };

        if let Some(err) = parse_err {
            return Err(err);
        }
        if let Some((mode, accent)) = changed_theme
            && !crate::kernel::is_runtime_deferred()
        {
            Theme::new(mode, accent).apply();
        }
        if let Some((sounds, vibrate, Some(hook))) = changed_feedback {
            hook(sounds, vibrate);
        }
        for cb in listeners {
            cb();
        }
        Ok(())
    }

    /// Applies the stored [`ThemeMode`] and [`WpAccent`] to the active `nsh-wpui` [`Theme`].
    pub fn sync_theme(&self) {
        let (mode, accent) = {
            let mut inner = self.inner.borrow_mut();
            inner.pending_theme_sync = false;
            (inner.data.theme, inner.data.accent)
        };
        Theme::new(mode, accent).apply();
    }

    /// Flushes any deferred theme synchronization queued outside the reactive runtime.
    pub fn flush_theme_sync(&self) {
        let pending = {
            let mut inner = self.inner.borrow_mut();
            let pending = inner.pending_theme_sync;
            inner.pending_theme_sync = false;
            pending
        };
        if pending {
            self.sync_theme();
        }
    }

    /// Registers a callback invoked with `(sounds, vibrate)` whenever feedback preferences change.
    pub fn register_feedback_hook(&self, hook: impl Fn(bool, bool) + 'static) {
        let (sounds, vibrate, hook_rc) = {
            let mut inner = self.inner.borrow_mut();
            let hook_rc: FeedbackHook = Rc::new(hook);
            inner.feedback_hook = Some(hook_rc.clone());
            (inner.data.sounds, inner.data.vibrate, hook_rc)
        };
        hook_rc(sounds, vibrate);
    }

    /// Monotonic revision counter incremented on every mutation.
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

    fn save_to_disk(inner: &SettingsStoreInner) {
        let Some(path) = &inner.persist_path else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&inner.data.to_json_value()) {
            let _ = std::fs::write(path, json);
        }
    }
}
