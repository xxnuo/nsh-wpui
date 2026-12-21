//! Windows Phone OS runtime kernel (`AppKernel`), managing application
//! manifests, settings, VFS, Live Tiles, Action Center notifications, app
//! lifecycle/backstack, and the TSX `WpKernel` module.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nsh_core::prelude::*;

pub mod bus;
pub mod manifest;
pub mod settings;
pub mod vfs;

pub use bus::{
    ActionCenterBus, AppLifecycle, AppState, LiveTileRecord, LiveTileStore, LiveTileUpdate,
    NotificationItem, RunningApp,
};
pub use manifest::{AppCategory, AppManifest, builtin_manifests};
pub use settings::{SettingsData, SettingsStore, parse_theme_mode, parse_wp_accent};
pub use vfs::{StorageUsage, Vfs, VfsEntry, VfsKind};

use crate::{theme::ActiveWpTheme, ui::shells::StartTileItem};

type Listener = Rc<dyn Fn()>;

/// Active system contract picker request surfaced by [`AppKernel`].
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ActivePickerRequest {
    /// Picker contract identifier (`"file-open"`, `"file-save"`, `"folder"`, `"share"`, `"open-with"`, `"photo"`, `"contact"`, `"phone-number"`, `"ringtone"`).
    pub kind: SharedString,
    /// Optional header title override.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Optional target path, MIME pattern, or share payload text.
    #[prop(skip_none)]
    pub target: Option<SharedString>,
    /// Requesting app identifier.
    #[prop(skip_none)]
    pub source_app: Option<SharedString>,
    /// Allows multi-selection when supported by the picker.
    #[prop(default)]
    pub multiple: bool,
}

impl ActivePickerRequest {
    /// Creates a new [`ActivePickerRequest`] for `kind`.
    pub fn new(kind: impl Into<SharedString>) -> Self {
        Self {
            kind: kind.into(),
            title: None,
            target: None,
            source_app: None,
            multiple: false,
        }
    }
}

/// Incoming call banner metadata coordinated through [`AppKernel`].
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct IncomingCallInfo {
    /// Caller display name.
    pub caller_name: SharedString,
    /// Caller phone number.
    pub caller_number: SharedString,
    /// Optional secondary line (e.g. `"mobile"` or `"work"`).
    #[prop(skip_none)]
    pub caller_label: Option<SharedString>,
}

/// Active full-screen phone call metadata coordinated through [`AppKernel`].
#[derive(Clone, Debug, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ActiveCallInfo {
    /// Remote party display name.
    pub caller_name: SharedString,
    /// Remote party phone number.
    pub caller_number: SharedString,
    /// Call status label (`"dialing"`, `"ringing"`, `"connected"`, `"on-hold"`, `"ended"`).
    pub status: SharedString,
    /// Elapsed call duration in seconds.
    #[prop(default)]
    pub duration_seconds: u32,
    /// Microphone mute toggle.
    #[prop(default)]
    pub muted: bool,
    /// Speakerphone toggle.
    #[prop(default)]
    pub speaker: bool,
    /// Hold toggle.
    #[prop(default)]
    pub on_hold: bool,
    /// Bluetooth audio routing toggle.
    #[prop(default)]
    pub bluetooth: bool,
}

/// Canonical runtime-safe state held inside [`AppKernel`].
pub struct KernelState {
    /// Static catalog of available system and store applications.
    pub manifests: Vec<AppManifest>,
    /// Persistent / in-memory system settings store.
    pub settings: SettingsStore,
    /// Virtual file system store.
    pub vfs: Vfs,
    /// Pinned Start Screen Live Tiles store.
    pub tiles: LiveTileStore,
    /// Notification and toast bus for Action Center.
    pub notifications: ActionCenterBus,
    /// Running apps, installation state, and Windows Phone opener backstack.
    pub lifecycle: AppLifecycle,
    /// Currently open system contract picker request, if any.
    pub active_picker: Option<ActivePickerRequest>,
    /// Whether the global Cortana & Search overlay is open.
    pub cortana_open: bool,
    /// Whether the Universal Volume Control (UVC) HUD overlay is open.
    pub volume_open: bool,
    /// Whether the "Slide down to power off" curtain is open.
    pub power_curtain_open: bool,
    /// Whether the OOBE first-boot wizard is open.
    pub oobe_open: bool,
    /// Currently ringing incoming call banner metadata, if any.
    pub incoming_call: Option<IncomingCallInfo>,
    /// Currently active full-screen phone call metadata, if any.
    pub active_call: Option<ActiveCallInfo>,
    back_handlers: Vec<(u64, Rc<dyn Fn() -> bool>)>,
    version: u64,
    pending_notify: bool,
    next_id: u64,
    listeners: Vec<(u64, Listener)>,
}

thread_local! {
    #[allow(
        clippy::missing_const_for_thread_local,
        reason = "consistent with thread-local cell guards"
    )]
    static DEFER_RUNTIME_NOTIFY: Cell<u32> = const { Cell::new(0) };
}

pub(crate) fn is_runtime_deferred() -> bool {
    DEFER_RUNTIME_NOTIFY.with(|c| c.get() > 0)
}

struct DeferRuntimeGuard;

impl DeferRuntimeGuard {
    fn enter() -> Self {
        DEFER_RUNTIME_NOTIFY.with(|c| c.set(c.get().saturating_add(1)));
        Self
    }
}

impl Drop for DeferRuntimeGuard {
    fn drop(&mut self) {
        DEFER_RUNTIME_NOTIFY.with(|c| c.set(c.get().saturating_sub(1)));
    }
}

fn with_deferred_runtime<R>(f: impl FnOnce() -> R) -> R {
    let _guard = DeferRuntimeGuard::enter();
    f()
}

/// Cheaply cloneable Windows Phone OS runtime handle over `Rc<RefCell<KernelState>>`.
///
/// All canonical state lives inside `Rc<RefCell<...>>` with explicit change
/// listeners, so plain `cargo test` unit tests and synchronous TSX `#[module]`
/// calls never require an active reactive engine runtime. Inside component
/// bodies, call [`AppKernel::use_version`] or [`AppKernel::subscribe_in_scope`]
/// to bridge mutations into reactive signals with automatic `cleanup`.
#[derive(Clone)]
pub struct AppKernel {
    inner: Rc<RefCell<KernelState>>,
}

impl Default for AppKernel {
    fn default() -> Self {
        Self::new()
    }
}

impl AppKernel {
    /// Creates a new [`AppKernel`] with persistent [`SettingsStore`] (when
    /// `nsh_core::data_dir()` is available), pre-seeded [`Vfs`], and all 22
    /// built-in Windows Phone manifests.
    pub fn new() -> Self {
        Self::build(SettingsStore::new())
    }

    /// Creates an isolated in-memory [`AppKernel`] suitable for unit tests.
    pub fn in_memory() -> Self {
        Self::build(SettingsStore::in_memory())
    }

    fn build(settings: SettingsStore) -> Self {
        let manifests = builtin_manifests();
        let vfs = Vfs::new();
        let tiles = LiveTileStore::from_manifests(&manifests);
        let notifications = ActionCenterBus::new();
        let lifecycle = AppLifecycle::from_manifests(manifests.clone());
        let oobe_open = settings.with_data(|d| d.first_run);

        let inner = Rc::new(RefCell::new(KernelState {
            manifests,
            settings: settings.clone(),
            vfs: vfs.clone(),
            tiles: tiles.clone(),
            notifications: notifications.clone(),
            lifecycle: lifecycle.clone(),
            active_picker: None,
            cortana_open: false,
            volume_open: false,
            power_curtain_open: false,
            oobe_open,
            incoming_call: None,
            active_call: None,
            back_handlers: Vec::new(),
            version: 0,
            pending_notify: false,
            next_id: 1,
            listeners: Vec::new(),
        }));

        // Forward any sub-store mutations to AppKernel subscribers without
        // creating strong Rc cycles.
        let forward = || {
            let weak = Rc::downgrade(&inner);
            move || {
                if let Some(rc) = weak.upgrade() {
                    Self::bump_and_notify(&rc);
                }
            }
        };
        settings.subscribe(forward());
        vfs.subscribe(forward());
        tiles.subscribe(forward());
        notifications.subscribe(forward());
        lifecycle.subscribe(forward());

        Self { inner }
    }

    fn bump_and_notify(rc: &Rc<RefCell<KernelState>>) {
        let listeners: Vec<Listener> = {
            let Ok(mut state) = rc.try_borrow_mut() else {
                return;
            };
            state.version = state.version.wrapping_add(1);
            if is_runtime_deferred() {
                state.pending_notify = true;
                return;
            }
            state.pending_notify = false;
            state.listeners.iter().map(|(_, cb)| cb.clone()).collect()
        };
        for cb in listeners {
            cb();
        }
    }

    fn mutate<R>(&self, f: impl FnOnce(&mut KernelState) -> R) -> R {
        let (out, listeners) = {
            let mut state = self.inner.borrow_mut();
            let out = f(&mut state);
            state.version = state.version.wrapping_add(1);
            if is_runtime_deferred() {
                state.pending_notify = true;
                return out;
            }
            state.pending_notify = false;
            let listeners: Vec<Listener> =
                state.listeners.iter().map(|(_, cb)| cb.clone()).collect();
            (out, listeners)
        };
        for cb in listeners {
            cb();
        }
        out
    }

    /// Flushes deferred theme synchronization, queued toasts, and UI change
    /// listeners inside an active engine reactive runtime (`Runtime::enter()`).
    pub fn flush_runtime_effects(&self) {
        self.settings().flush_theme_sync();
        self.notifications().flush_pending_toasts();
        let listeners: Vec<Listener> = {
            let mut state = self.inner.borrow_mut();
            if !state.pending_notify {
                return;
            }
            state.pending_notify = false;
            state.listeners.iter().map(|(_, cb)| cb.clone()).collect()
        };
        for cb in listeners {
            cb();
        }
    }

    /// Reads [`KernelState`] immutably.
    pub fn with_state<R>(&self, f: impl FnOnce(&KernelState) -> R) -> R {
        let state = self.inner.borrow();
        f(&state)
    }

    /// Returns the catalog manifests registered with this kernel.
    pub fn manifests(&self) -> Vec<AppManifest> {
        self.inner.borrow().manifests.clone()
    }

    /// Dynamically registers an additional application manifest into both [`KernelState`]
    /// and [`AppLifecycle`]. No-op if `manifest.id` is already registered.
    pub fn register_manifest(&self, manifest: AppManifest) {
        if self
            .inner
            .borrow()
            .manifests
            .iter()
            .any(|m| m.id == manifest.id)
        {
            return;
        }
        self.lifecycle().register_manifest(manifest.clone());
        self.mutate(|state| {
            if !state.manifests.iter().any(|m| m.id == manifest.id) {
                state.manifests.push(manifest);
            }
        });
    }

    /// Returns the [`SettingsStore`] handle.
    pub fn settings(&self) -> SettingsStore {
        self.inner.borrow().settings.clone()
    }

    /// Returns the [`Vfs`] handle.
    pub fn vfs(&self) -> Vfs {
        self.inner.borrow().vfs.clone()
    }

    /// Returns the [`LiveTileStore`] handle.
    pub fn tiles(&self) -> LiveTileStore {
        self.inner.borrow().tiles.clone()
    }

    /// Returns the [`ActionCenterBus`] handle.
    pub fn notifications(&self) -> ActionCenterBus {
        self.inner.borrow().notifications.clone()
    }

    /// Returns the [`AppLifecycle`] handle.
    pub fn lifecycle(&self) -> AppLifecycle {
        self.inner.borrow().lifecycle.clone()
    }

    /// Monotonic revision counter incremented on any kernel or sub-store mutation.
    pub fn version(&self) -> u64 {
        self.inner.borrow().version
    }

    /// Subscribes a listener invoked whenever kernel or sub-store state changes.
    pub fn subscribe(&self, listener: impl Fn() + 'static) -> u64 {
        let mut state = self.inner.borrow_mut();
        let id = state.next_id;
        state.next_id += 1;
        state.listeners.push((id, Rc::new(listener)));
        id
    }

    /// Unregisters a subscription created by [`AppKernel::subscribe`].
    pub fn unsubscribe(&self, id: u64) {
        self.inner.borrow_mut().listeners.retain(|(i, _)| *i != id);
    }

    /// Subscribes `on_change` within the active component scope and automatically
    /// unsubscribes via `cleanup(...)` when the scope unmounts.
    ///
    /// Must only be called inside an active reactive component body.
    pub fn subscribe_in_scope(&self, on_change: impl Fn() + 'static) {
        let id = self.subscribe(on_change);
        let kernel = self.clone();
        cleanup(move || kernel.unsubscribe(id));
    }

    /// Lazily creates a reactive [`ReadSignal<u64>`] tracking [`AppKernel::version`]
    /// inside an active component body, unsubscribing automatically on `cleanup`.
    ///
    /// Must only be called inside an active reactive component body (never in
    /// plain unit tests or sync `#[module]` calls).
    pub fn use_version(&self) -> ReadSignal<u64> {
        let ver = signal(self.version());
        let kernel_for_cb = self.clone();
        let id = self.subscribe(move || {
            if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some() {
                let _ = ver.try_set(kernel_for_cb.version());
            }
        });
        let kernel_for_cleanup = self.clone();
        cleanup(move || kernel_for_cleanup.unsubscribe(id));
        ver.read_only()
    }

    /// Installs `id` in [`AppLifecycle`].
    pub fn install(&self, id: &str) -> Result<bool, SharedString> {
        self.lifecycle().install(id)
    }

    /// Uninstalls removable `id` and unpins its tile from [`LiveTileStore`].
    pub fn uninstall(&self, id: &str) -> Result<bool, SharedString> {
        let removed = self.lifecycle().uninstall(id)?;
        if removed {
            self.tiles().unpin(id);
        }
        Ok(removed)
    }

    /// Launches `id` (or opens the Cortana overlay when `id == "cortana"`).
    pub fn launch(&self, id: &str, args: Option<SharedString>) -> Result<RunningApp, SharedString> {
        if id == "cortana" {
            self.set_cortana_open(true);
            let manifest = self
                .lifecycle()
                .manifest("cortana")
                .unwrap_or_else(|| AppManifest::new("cortana", "Cortana", crate::IconName::Mic));
            return Ok(RunningApp {
                id: manifest.id,
                name: manifest.name,
                icon: manifest.icon,
                accent: manifest.accent,
                state: AppState::Running,
                args,
                opener: self.lifecycle().foreground_id(),
                fullscreen: false,
                active: true,
            });
        }
        self.lifecycle().launch(id, args)
    }

    /// Navigates back to the Start Screen while keeping running apps in Task Switcher.
    pub fn go_home(&self) {
        self.set_cortana_open(false);
        self.lifecycle().go_home();
    }

    /// Registers an in-app back handler and returns its registration id.
    ///
    /// Handlers are dispatched in LIFO order by [`AppKernel::dispatch_back_handlers`]
    /// and [`AppKernel::go_back`] before closing the foreground app.
    pub fn push_back_handler(&self, handler: impl Fn() -> bool + 'static) -> u64 {
        let mut state = self.inner.borrow_mut();
        let id = state.next_id;
        state.next_id += 1;
        state.back_handlers.push((id, Rc::new(handler)));
        id
    }

    /// Unregisters a previously registered back handler id.
    pub fn remove_back_handler(&self, id: u64) {
        self.inner.borrow_mut().back_handlers.retain(|(i, _)| *i != id);
    }

    /// Registers an in-app back handler within the current reactive component scope
    /// and removes it automatically when that component unmounts.
    pub fn use_back_handler(&self, handler: impl Fn() -> bool + 'static) {
        let id = self.push_back_handler(handler);
        let kernel = self.clone();
        cleanup(move || kernel.remove_back_handler(id));
    }

    /// Dispatches registered in-app back handlers in LIFO order.
    ///
    /// Returns `true` if a handler consumed the back press.
    pub fn dispatch_back_handlers(&self) -> bool {
        let handlers: Vec<Rc<dyn Fn() -> bool>> = self
            .inner
            .borrow()
            .back_handlers
            .iter()
            .rev()
            .map(|(_, cb)| cb.clone())
            .collect();
        for cb in handlers {
            if cb() {
                return true;
            }
        }
        false
    }

    /// Pops overlays/pickers, in-app back handlers, or the foreground app along the Windows Phone backstack.
    pub fn go_back(&self) -> bool {
        if self.active_picker().is_some() {
            self.set_active_picker(None);
            return true;
        }
        if self.power_curtain_open() {
            self.set_power_curtain_open(false);
            return true;
        }
        if self.cortana_open() {
            self.set_cortana_open(false);
            return true;
        }
        if self.volume_open() {
            self.set_volume_open(false);
            return true;
        }
        if self.lifecycle().foreground_id().is_some() && self.dispatch_back_handlers() {
            return true;
        }
        self.lifecycle().go_back()
    }

    /// Returns all currently pinned Start tiles.
    pub fn start_tiles(&self) -> Vec<StartTileItem> {
        self.tiles().tiles()
    }

    /// Applies an incremental [`LiveTileUpdate`] to tile `id`.
    pub fn push_tile_update(&self, id: &str, update: LiveTileUpdate) -> bool {
        self.tiles().push_update(id, update)
    }

    /// Pushes a notification to Action Center (and fires a toast in reactive runtimes).
    pub fn notify(&self, item: NotificationItem) -> SharedString {
        self.notifications().push(item)
    }

    /// Returns the active system contract picker request, if any.
    pub fn active_picker(&self) -> Option<ActivePickerRequest> {
        self.inner.borrow().active_picker.clone()
    }

    /// Sets or clears the active system contract picker request.
    pub fn set_active_picker(&self, req: Option<ActivePickerRequest>) {
        self.mutate(|s| s.active_picker = req);
    }

    /// Returns whether the global Cortana overlay is open.
    pub fn cortana_open(&self) -> bool {
        self.inner.borrow().cortana_open
    }

    /// Sets whether the global Cortana overlay is open.
    pub fn set_cortana_open(&self, open: bool) {
        self.mutate(|s| s.cortana_open = open);
    }

    /// Returns whether the Universal Volume Control (UVC) overlay is open.
    pub fn volume_open(&self) -> bool {
        self.inner.borrow().volume_open
    }

    /// Sets whether the Universal Volume Control (UVC) overlay is open.
    pub fn set_volume_open(&self, open: bool) {
        self.mutate(|s| s.volume_open = open);
    }

    /// Returns whether the "Slide down to power off" curtain is open.
    pub fn power_curtain_open(&self) -> bool {
        self.inner.borrow().power_curtain_open
    }

    /// Sets whether the "Slide down to power off" curtain is open.
    pub fn set_power_curtain_open(&self, open: bool) {
        self.mutate(|s| s.power_curtain_open = open);
    }

    /// Returns whether the OOBE first-boot wizard is open.
    pub fn oobe_open(&self) -> bool {
        self.inner.borrow().oobe_open
    }

    /// Sets whether the OOBE first-boot wizard is open.
    pub fn set_oobe_open(&self, open: bool) {
        self.mutate(|s| s.oobe_open = open);
    }

    /// Returns the incoming call banner state, if ringing.
    pub fn incoming_call(&self) -> Option<IncomingCallInfo> {
        self.inner.borrow().incoming_call.clone()
    }

    /// Sets or clears the incoming call banner state.
    pub fn set_incoming_call(&self, call: Option<IncomingCallInfo>) {
        self.mutate(|s| s.incoming_call = call);
    }

    /// Returns the active full-screen phone call state, if any.
    pub fn active_call(&self) -> Option<ActiveCallInfo> {
        self.inner.borrow().active_call.clone()
    }

    /// Sets or clears the active full-screen phone call state.
    pub fn set_active_call(&self, call: Option<ActiveCallInfo>) {
        self.mutate(|s| s.active_call = call);
    }
}

thread_local! {
    static ACTIVE_KERNEL: RefCell<Option<AppKernel>> = const { RefCell::new(None) };
}

/// Returns the active thread-local [`AppKernel`], creating a default one lazily if unset.
pub fn active_kernel() -> AppKernel {
    ACTIVE_KERNEL.with_borrow_mut(|slot| {
        if let Some(existing) = slot {
            existing.clone()
        } else {
            let kernel = AppKernel::new();
            *slot = Some(kernel.clone());
            kernel
        }
    })
}

/// Replaces the active thread-local [`AppKernel`] used by [`WpKernel`].
pub fn set_active_kernel(kernel: AppKernel) {
    ACTIVE_KERNEL.with_borrow_mut(|slot| {
        *slot = Some(kernel);
    });
}

/// Provides `kernel` via NSH component context (when inside a reactive runtime)
/// and sets it as the active thread-local kernel for [`WpKernel`] module calls.
pub fn provide_app_kernel(kernel: AppKernel) -> AppKernel {
    set_active_kernel(kernel.clone());
    if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some() {
        provide_context(kernel.clone());
    }
    kernel
}

/// Returns the nearest [`AppKernel`] from component context, falling back to
/// the active thread-local kernel if initialized.
pub fn use_app_kernel() -> Option<AppKernel> {
    if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some()
        && let Some(ctx) = use_context::<AppKernel>()
    {
        return Some(ctx);
    }
    ACTIVE_KERNEL.with_borrow(Clone::clone)
}

/// Windows Phone OS runtime module exported to TSX as `WpKernel`.
#[module]
pub struct WpKernel;

#[module]
impl WpKernel {
    /// Returns all registered application manifests in the catalog.
    pub fn apps() -> Vec<AppManifest> {
        active_kernel().manifests()
    }

    /// Returns all currently installed application manifests sorted by name.
    pub fn installed_apps() -> Vec<AppManifest> {
        active_kernel().lifecycle().installed()
    }

    /// Installs `id` by `id` (`true` if newly installed, `false` if already installed).
    pub fn install(id: SharedString, cx: CallCx) -> Result<bool, JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .install(&id)
                .map_err(|e| JsError::Error(e.to_string()))
        });
        if matches!(res, Ok(true)) {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Uninstalls a removable app by `id` and unpins its tile from Start.
    pub fn uninstall(id: SharedString, cx: CallCx) -> Result<bool, JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .uninstall(&id)
                .map_err(|e| JsError::Error(e.to_string()))
        });
        if matches!(res, Ok(true)) {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Launches (or brings to foreground) an installed app with optional `args`.
    pub fn launch(
        id: SharedString,
        args: Option<SharedString>,
        cx: CallCx,
    ) -> Result<RunningApp, JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .launch(&id, args)
                .map_err(|e| JsError::Error(e.to_string()))
        });
        if res.is_ok() {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Navigates back to the Start Screen while keeping running apps suspended.
    pub fn go_home(cx: CallCx) {
        let kernel = active_kernel();
        with_deferred_runtime(|| kernel.go_home());
        cx.start(async move {
            kernel.flush_runtime_effects();
        });
    }

    /// Pops the active overlay or foreground app along the Windows Phone backstack.
    pub fn go_back(cx: CallCx) -> bool {
        let kernel = active_kernel();
        let handled = with_deferred_runtime(|| kernel.go_back());
        if handled {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        handled
    }

    /// Returns all running and suspended app instances.
    pub fn running() -> Vec<RunningApp> {
        active_kernel().lifecycle().running()
    }

    /// Returns the active Windows Phone opener backstack of app ids.
    pub fn backstack() -> Vec<SharedString> {
        active_kernel().lifecycle().backstack()
    }

    /// Reads a setting value by key (supports snake_case and camelCase keys).
    pub fn get_setting(key: SharedString) -> Option<SharedString> {
        active_kernel().settings().get_string(&key)
    }

    /// Updates a setting value by key from string/JSON text and syncs theme/feedback.
    pub fn set_setting(key: SharedString, val: SharedString, cx: CallCx) -> Result<(), JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .settings()
                .set_string(&key, &val)
                .map_err(|e| JsError::Type(e.to_string()))
        });
        if res.is_ok() {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Pushes a live update payload to the pinned tile identified by `id`.
    pub fn push_tile_update(id: SharedString, update: LiveTileUpdate, cx: CallCx) -> bool {
        let kernel = active_kernel();
        let changed = with_deferred_runtime(|| kernel.push_tile_update(&id, update));
        if changed {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        changed
    }

    /// Pushes a notification to Action Center and fires a banner toast when in runtime.
    pub fn notify(item: NotificationItem, cx: CallCx) -> SharedString {
        let kernel = active_kernel();
        let id = with_deferred_runtime(|| kernel.notify(item));
        cx.start(async move {
            kernel.flush_runtime_effects();
        });
        id
    }

    /// Returns all active notifications in Action Center (newest first).
    pub fn notifications() -> Vec<NotificationItem> {
        active_kernel().notifications().notifications()
    }

    /// Dismisses a notification from Action Center by `id`.
    pub fn dismiss_notification(id: SharedString, cx: CallCx) -> bool {
        let kernel = active_kernel();
        let dismissed = with_deferred_runtime(|| kernel.notifications().dismiss(&id));
        if dismissed {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        dismissed
    }

    /// Clears all notifications from Action Center.
    pub fn clear_notifications(cx: CallCx) {
        let kernel = active_kernel();
        with_deferred_runtime(|| kernel.notifications().clear_all());
        cx.start(async move {
            kernel.flush_runtime_effects();
        });
    }

    /// Lists direct children of VFS directory `dir`.
    pub fn vfs_list(dir: SharedString) -> Vec<VfsEntry> {
        active_kernel().vfs().list(&dir)
    }

    /// Reads UTF-8 text content from VFS file `path`.
    pub fn vfs_read(path: SharedString) -> Result<SharedString, JsError> {
        active_kernel()
            .vfs()
            .read_text(&path)
            .map_err(|e| JsError::Error(e.to_string()))
    }

    /// Writes UTF-8 text content to VFS file `path` with `mime` type.
    pub fn vfs_write(
        path: SharedString,
        mime: SharedString,
        text: SharedString,
        cx: CallCx,
    ) -> Result<VfsEntry, JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .vfs()
                .write_text(&path, Some(&mime), &text)
                .map_err(|e| JsError::Error(e.to_string()))
        });
        if res.is_ok() {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Creates directory `dir` (and any missing parents) in VFS.
    pub fn vfs_mkdir(dir: SharedString, cx: CallCx) -> Result<VfsEntry, JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .vfs()
                .mkdir(&dir)
                .map_err(|e| JsError::Error(e.to_string()))
        });
        if res.is_ok() {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Removes a file or directory recursively from VFS.
    pub fn vfs_remove(path: SharedString, cx: CallCx) -> Result<(), JsError> {
        let kernel = active_kernel();
        let res = with_deferred_runtime(|| {
            kernel
                .vfs()
                .remove(&path)
                .map_err(|e| JsError::Error(e.to_string()))
        });
        if res.is_ok() {
            cx.start(async move {
                kernel.flush_runtime_effects();
            });
        }
        res
    }

    /// Returns Storage Sense category usage statistics across VFS.
    pub fn vfs_usage() -> StorageUsage {
        active_kernel().vfs().usage_by_category()
    }

    /// Subscribes a TSX callback invoked with the monotonic kernel version on changes.
    pub fn on_change(#[args(version)] listener: Callback<u64>) -> Stop {
        let kernel = active_kernel();
        let k_cb = kernel.clone();
        let id = kernel.subscribe(move || {
            listener.post(k_cb.version());
        });
        Stop::new(move || kernel.unsubscribe(id))
    }
}

/// Registers the `WpKernel` TSX module into `registry`.
pub fn register(registry: &mut Registry) {
    registry.module::<WpKernel>();
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::{IconName, StartTileSize, ThemeMode, WpAccent};

    #[test]
    fn manifests_cover_all_builtin_apps() {
        let manifests = builtin_manifests();
        assert_eq!(manifests.len(), 22);
        for id in [
            "settings",
            "people",
            "phone",
            "messaging",
            "outlook",
            "calendar",
            "music",
            "radio",
            "photos",
            "camera",
            "alarms",
            "store",
            "games",
            "files",
            "storage",
            "battery",
            "calculator",
            "weather",
            "maps",
            "ie",
            "office",
            "cortana",
        ] {
            assert!(
                manifests.iter().any(|m| m.id.as_ref() == id),
                "missing builtin manifest `{id}`"
            );
        }
    }

    #[test]
    fn settings_store_updates_and_notifies_without_runtime() {
        let store = SettingsStore::in_memory();
        let hits = Rc::new(Cell::new(0_u32));
        let hits_cb = hits.clone();
        let sub = store.subscribe(move || hits_cb.set(hits_cb.get() + 1));

        assert_eq!(store.get_string("theme").as_deref(), Some("dark"));
        assert_eq!(store.get_string("moreTiles").as_deref(), Some("true"));

        store.set_string("theme", "light").unwrap();
        store.set_string("accent", "emerald").unwrap();
        store.set_string("moreTiles", "false").unwrap();
        store.set_string("ringerVolume", "42").unwrap();

        let snap = store.data();
        assert_eq!(snap.theme, ThemeMode::Light);
        assert_eq!(snap.accent, WpAccent::Emerald);
        assert!(!snap.more_tiles);
        assert_eq!(snap.ringer_volume, 30);
        assert_eq!(hits.get(), 4);

        store.unsubscribe(sub);
        store.set_string("wifi", "false").unwrap();
        assert_eq!(hits.get(), 4);
    }

    #[test]
    fn vfs_crud_and_usage_work_without_runtime() {
        let vfs = Vfs::new();
        assert!(vfs.exists("/Documents"));
        assert!(vfs.exists("/Pictures/Camera Roll"));
        assert!(vfs.read_text("/Documents/Welcome.wdoc").is_ok());

        vfs.mkdir("/Documents/Projects").unwrap();
        vfs.write_text(
            "/Documents/Projects/Plan.txt",
            Some("text/plain"),
            "hello wp",
        )
        .unwrap();
        assert_eq!(
            vfs.read_text("/Documents/Projects/Plan.txt")
                .unwrap()
                .as_ref(),
            "hello wp"
        );

        vfs.rename("/Documents/Projects/Plan.txt", "Roadmap.txt")
            .unwrap();
        assert!(!vfs.exists("/Documents/Projects/Plan.txt"));
        assert!(vfs.exists("/Documents/Projects/Roadmap.txt"));

        vfs.copy_path("/Documents/Projects/Roadmap.txt", "/Downloads/Roadmap.txt")
            .unwrap();
        assert!(vfs.exists("/Downloads/Roadmap.txt"));

        let docs = vfs.find_by_mime("image/");
        assert!(!docs.is_empty());

        let usage = vfs.usage_by_category();
        assert!(usage.total > 0);
        assert!(usage.documents > 0);

        vfs.remove("/Documents/Projects").unwrap();
        assert!(!vfs.exists("/Documents/Projects/Roadmap.txt"));
    }

    #[test]
    fn kernel_lifecycle_tiles_and_action_center_work_without_runtime() {
        let kernel = AppKernel::in_memory();
        set_active_kernel(kernel.clone());

        assert!(kernel.uninstall("settings").is_err());
        assert!(kernel.uninstall("weather").unwrap());
        assert!(!kernel.lifecycle().is_installed("weather"));
        assert!(!kernel.tiles().is_pinned("weather"));

        assert!(kernel.install("weather").unwrap());
        assert!(
            kernel
                .lifecycle()
                .new_apps()
                .iter()
                .any(|id| id.as_ref() == "weather")
        );

        let phone = kernel.launch("phone", None).unwrap();
        assert_eq!(phone.id.as_ref(), "phone");
        assert!(phone.active);

        let people = kernel.launch("people", Some("contact:1".into())).unwrap();
        assert_eq!(people.opener.as_deref(), Some("phone"));
        assert_eq!(WpKernel::backstack().len(), 2);

        assert!(kernel.go_back());
        assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("phone"));

        kernel.go_home();
        assert!(kernel.lifecycle().foreground().is_none());
        assert!(!WpKernel::running().is_empty());

        assert!(
            kernel.push_tile_update(
                "outlook",
                LiveTileUpdate::new()
                    .count(7)
                    .subtitle("Inbox updated")
                    .back("Mom", "Dinner at 7"),
            )
        );
        let outlook_rec = kernel.tiles().record("outlook").unwrap();
        assert_eq!(outlook_rec.count, Some(7));
        assert_eq!(outlook_rec.back_title.as_deref(), Some("Mom"));

        let mut tile = StartTileItem::new("files", "Files").size(StartTileSize::Medium);
        tile.icon = Some(IconName::Folder);
        kernel.tiles().pin(tile);
        assert!(kernel.tiles().is_pinned("files"));

        let notif_id =
            kernel.notify(NotificationItem::new("", "messaging", "Alex").body("On my way"));
        assert_eq!(WpKernel::notifications().len(), 1);
        assert_eq!(kernel.notifications().unread_count(Some("messaging")), 1);
        assert!(kernel.notifications().dismiss(&notif_id));
        assert!(WpKernel::notifications().is_empty());
    }
}
