//! Acceptance tests for `#[native_module("nsh-wpui")]` TSX exports, `.d.ts`
//! declaration completeness, documentation coverage, `CONTROLS.md` matrix parity,
//! and `WindowsIcons` coverage.

use std::{collections::HashSet, fs, path::Path};

use nsh_core::element::PropEnum;
use nsh_wpui::{IconName, WpAccent, WpFeedback, builtin_ringtones};

fn declarations() -> String {
    nsh_core::element::declarations(&nsh_wpui::registry(), &[])
}

#[test]
fn native_module_specifier_is_nsh_wpui() {
    assert_eq!(nsh_wpui::registry().specifier(), Some("nsh-wpui"));
}

#[test]
fn registry_has_no_undocumented_exports() {
    let missing = nsh_wpui::registry().undocumented();
    assert!(
        missing.is_empty(),
        "undocumented exports in nsh-wpui registry: {missing:?}"
    );
}

#[test]
fn every_control_family_from_controls_md_is_exported_in_tsx() {
    let ts = declarations();

    // Every component family #1–#142 in CONTROLS.md
    let required_components = [
        // #1 Button
        "Button",
        "IconButton",
        // #2 ButtonGroup
        "ButtonGroup",
        "ButtonGroupSeparator",
        "ButtonGroupText",
        // #3 HyperlinkButton
        "Link",
        // #4 Toggle
        "Toggle",
        "ToggleGroup",
        "ToggleGroupItem",
        // #5 Checkbox
        "Checkbox",
        // #6 ToggleSwitch
        "Switch",
        // #7 RadioGroup
        "RadioGroup",
        "Radio",
        // #8 Slider
        "Slider",
        // #9 Rating
        "Rating",
        // #10 Progress & Ring
        "Progress",
        "PerformanceProgressBar",
        "ProgressRing",
        // #11 Skeleton & Shimmer
        "Skeleton",
        "Shimmer",
        // #12 Typography
        "Heading",
        "Subheader",
        "Title",
        "Subtitle",
        "Body",
        "Caption",
        "Code",
        "Markdown",
        // #13 Icon
        "Icon",
        "IconCatalog",
        // #14 Badge & Chip
        "Badge",
        "FilterChip",
        // #15 Kbd & Shortcut
        "Kbd",
        "KbdGroup",
        "Shortcut",
        // #16 Avatar
        "Avatar",
        "AvatarBadge",
        "AvatarGroup",
        "AvatarGroupCount",
        // #17 Card / Panel / Surface
        "Card",
        "CardHeader",
        "CardTitle",
        "CardDescription",
        "CardAction",
        "CardContent",
        "CardFooter",
        "Panel",
        "Surface",
        "ImageCard",
        "MetroSection",
        // #18 AspectRatio & Marquee
        "AspectRatio",
        "Marquee",
        // #19 Separator & Empty
        "Separator",
        "Empty",
        "EmptyHeader",
        "EmptyMedia",
        "EmptyTitle",
        "EmptyDescription",
        "EmptyContent",
        // #20 Alert & ErrorBar
        "Alert",
        "AlertTitle",
        "AlertDescription",
        "AlertAction",
        "ErrorBar",
        // #21 Input & Textarea
        "Input",
        "Textarea",
        "PasswordBox",
        "InputGroup",
        "InputGroupAddon",
        "InputGroupButton",
        "InputGroupText",
        "InputGroupInput",
        "InputGroupTextarea",
        "InputGroupPasswordToggle",
        // #22 Number & OTP Input
        "NumberInput",
        "OtpInput",
        // #23 Field, Form & Label
        "Field",
        "FieldGroup",
        "FieldSet",
        "FieldLegend",
        "FieldLabel",
        "FieldTitle",
        "FieldDescription",
        "FieldError",
        "FieldSeparator",
        "FieldContent",
        "Label",
        "Form",
        "FormField",
        "FormItem",
        "FormLabel",
        "FormControl",
        "FormDescription",
        "FormMessage",
        // #24 Select / ListPicker
        "Select",
        "NativeSelect",
        // #25 AutoSuggestBox / Combobox
        "Combobox",
        // #26 Calendar, Date & Time
        "Calendar",
        "DatePicker",
        "TimePicker",
        // #27 ColorPicker
        "ColorPicker",
        // #28 StatusBar & Page
        "StatusBar",
        "Page",
        "PageHeader",
        // #29 Panorama & WinRT Hub
        "Panorama",
        "PanoramaSection",
        "Hub",
        "HubSection",
        // #30 Pivot
        "Pivot",
        "PivotItem",
        // #31 ApplicationBar & WinRT CommandBar
        "ApplicationBar",
        "AppBarButton",
        "AppBarToggleButton",
        "AppBarSeparator",
        "AppBarMenuItem",
        "CommandBar",
        // #32 Tabs
        "Tabs",
        "TabsList",
        "TabsTrigger",
        "TabsContent",
        "Tab",
        // #33 Sidebar / SplitView
        "Sidebar",
        "SidebarSection",
        "SidebarItem",
        "SidebarHeader",
        "SidebarFooter",
        "SidebarTrigger",
        "MasterDetails",
        "TitleBar",
        // #34 Breadcrumb, Pagination, Stepper, Menubar, NavigationMenu
        "Breadcrumb",
        "BreadcrumbList",
        "BreadcrumbItem",
        "BreadcrumbLink",
        "BreadcrumbPage",
        "BreadcrumbSeparator",
        "BreadcrumbEllipsis",
        "Pagination",
        "PaginationContent",
        "PaginationItem",
        "PaginationLink",
        "PaginationPrevious",
        "PaginationNext",
        "PaginationEllipsis",
        "Stepper",
        "StepperItem",
        "Menubar",
        "MenubarMenu",
        "MenubarTrigger",
        "MenubarContent",
        "MenubarItem",
        "MenubarCheckboxItem",
        "MenubarSeparator",
        "NavigationMenu",
        "NavigationMenuList",
        "NavigationMenuItem",
        "NavigationMenuTrigger",
        "NavigationMenuContent",
        "NavigationMenuLink",
        // #35 LiveTile & TileGrid
        "Tile",
        "TileGrid",
        "BannerTile",
        // #36 LongListSelector / JumpList
        "JumpList",
        "JumpListGroup",
        // #37 ListItem, Item & DescriptionList
        "ListItem",
        "Item",
        "ItemGroup",
        "ItemSeparator",
        "ItemMedia",
        "ItemContent",
        "ItemTitle",
        "ItemDescription",
        "ItemActions",
        "ItemHeader",
        "ItemFooter",
        "DescriptionList",
        "DescriptionItem",
        "DescriptionTerm",
        "DescriptionDetails",
        // #38 Table & DataTable
        "Table",
        "TableHeader",
        "TableBody",
        "TableFooter",
        "TableRow",
        "TableHead",
        "TableCell",
        "TableCaption",
        "DataTable",
        // #39 Tree, Accordion, Collapsible
        "Tree",
        "Accordion",
        "AccordionItem",
        "AccordionTrigger",
        "AccordionPanel",
        "Collapsible",
        "CollapsibleTrigger",
        "CollapsibleContent",
        // #40 Carousel / FlipView & Resizable & Scroll
        "Carousel",
        "CarouselContent",
        "CarouselItem",
        "CarouselPrevious",
        "CarouselNext",
        "ResizablePanelGroup",
        "ResizablePanel",
        "ScrollArea",
        "Scrollbar",
        // #41 Chat / Messaging
        "MessageGroup",
        "Message",
        "MessageAvatar",
        "MessageContent",
        "MessageHeader",
        "MessageFooter",
        "MessageScrollerProvider",
        "MessageScroller",
        "MessageScrollerViewport",
        "MessageScrollerContent",
        "MessageScrollerItem",
        "MessageScrollerButton",
        "BubbleGroup",
        "Bubble",
        "BubbleContent",
        "BubbleReactions",
        "Attachment",
        "AttachmentMedia",
        "AttachmentContent",
        "AttachmentTitle",
        "AttachmentDescription",
        "AttachmentActions",
        "AttachmentAction",
        "AttachmentTrigger",
        "AttachmentGroup",
        "Marker",
        "MarkerIcon",
        "MarkerContent",
        "DirectionProvider",
        // #42 Charts (default `chart` feature)
        "LineChart",
        "AreaChart",
        "BarChart",
        "PieChart",
        "ChartContainer",
        "ChartTooltipContent",
        "ChartLegendContent",
        // #43 Dialog & MessageBox
        "AlertDialog",
        "AlertDialogTrigger",
        "AlertDialogContent",
        "AlertDialogHeader",
        "AlertDialogFooter",
        "AlertDialogTitle",
        "AlertDialogDescription",
        "AlertDialogAction",
        "AlertDialogCancel",
        "Dialog",
        "DialogTrigger",
        "DialogContent",
        "DialogHeader",
        "DialogFooter",
        "DialogTitle",
        "DialogDescription",
        "DialogClose",
        // #44 Sheet & Drawer
        "Sheet",
        "SheetTrigger",
        "SheetContent",
        "SheetHeader",
        "SheetFooter",
        "SheetTitle",
        "SheetDescription",
        "SheetClose",
        "Drawer",
        "DrawerTrigger",
        "DrawerContent",
        "DrawerHeader",
        "DrawerFooter",
        "DrawerTitle",
        "DrawerDescription",
        "DrawerClose",
        // #45 Menus & Command
        "Menu",
        "MenuItem",
        "MenuSeparator",
        "MenuLabel",
        "ContextMenu",
        "ContextMenuTrigger",
        "ContextMenuContent",
        "ContextMenuItem",
        "ContextMenuCheckboxItem",
        "ContextMenuRadioGroup",
        "ContextMenuRadioItem",
        "ContextMenuSeparator",
        "ContextMenuLabel",
        "ContextMenuShortcut",
        "DropdownMenu",
        "DropdownMenuTrigger",
        "DropdownMenuContent",
        "DropdownMenuItem",
        "DropdownMenuCheckboxItem",
        "DropdownMenuSeparator",
        "DropdownMenuLabel",
        "Command",
        "CommandDialog",
        // #46 Popover, HoverCard, Tooltip
        "Popover",
        "HoverCard",
        "Tooltip",
        // #47 Toast & SelectionBar
        "Toaster",
        "ToasterOutlet",
        "SelectionBar",
        "SelectionBarAction",
        // #48 Theme Runtime
        "ThemeScope",
        // #49 Whole-System Shell & Nav Keys
        "WpShell",
        "SystemNavBar",
        // #50 Action Center
        "ActionCenter",
        "ActionCenterToggle",
        // #51 Lock Screen
        "LockScreen",
        // #52 Start Screen & App List
        "StartScreen",
        "AppList",
        // #53 Task Switcher & Navigation Frame
        "TaskSwitcher",
        "NavigationFrame",
        // #54–#62 R1 Controls & Motion
        "MediaPlayer",
        "InkPresenter",
        "Map",
        "CameraViewfinder",
        "Lens",
        "SemanticZoom",
        "ListView",
        "MetroGridHelper",
        "SlideInAnimationGroup",
        // #63–#73 R2 Soft Input, Logo & Shell HUD
        "WordFlowKeyboard",
        "PhoneDialerPad",
        "PinPad",
        "WindowsLogo",
        "VolumeOverlay",
        "OobeWizard",
        "PowerOffCurtain",
        "CortanaOverlay",
        "IncomingCallBanner",
        "PhoneCallScreen",
        // #75–#83 R3 System Contract Pickers
        "FileOpenPicker",
        "FileSavePicker",
        "FolderPicker",
        "SharePicker",
        "OpenWithPicker",
        "PhotoChooser",
        "ContactPicker",
        "PhoneNumberChooser",
        "RingtoneChooser",
        // #84–#105 R4 Whole-System OS Shell & 21 Built-in System Apps
        "WpOsShell",
        "SettingsApp",
        "PeopleApp",
        "PhoneApp",
        "MessagingApp",
        "OutlookMailApp",
        "CalendarApp",
        "MusicVideoApp",
        "FmRadioApp",
        "PhotosApp",
        "CameraApp",
        "AlarmsApp",
        "StoreApp",
        "GamesApp",
        "FilesApp",
        "StorageSenseApp",
        "BatterySaverApp",
        "CalculatorApp",
        "WeatherApp",
        "MapsApp",
        "BrowserApp",
        "OfficeApp",
        // Visual Studio WPToolkit, WP8 WinRT XAML & Coding4Fun controls
        "WrapPanel",
        "HubTile",
        "ExpanderView",
        "PhoneTextBox",
        "LongListMultiSelector",
        "TransferControl",
        "TurnstileFeather",
        "TurnstileFeatherItem",
        "GridView",
        "PickerFlyout",
        "ListPickerFlyout",
        "RoundButton",
        "RoundToggleButton",
        "InputPrompt",
        "AboutPrompt",
        "TimeSpanPicker",
        "LoopingSelector",
        "RecurringDaysPicker",
        "SpeechTextBox",
        "RelativeTimeText",
        "ColorHexagonPicker",
        "ChatBubbleTextBox",
        "AppBarPrompt",
        "ProgressOverlay",
        "MetroFlow",
        "TileNotification",
        "MemoryCounter",
        // Newly ported WPToolkit, Maps, Cimbalino & Coding4Fun controls
        "CustomMessageBox",
        "HeaderedContentControl",
        "HeaderedItemsControl",
        "GestureListener",
        "PropertyGrid",
        "Pushpin",
        "UserLocationMarker",
        "ChatBubble",
        "SuperSlider",
        "ColorSlider",
        "ColorSpectrumPicker",
        "ImageTile",
        "OpacityToggleButton",
        "RectangularButton",
        "MessagePrompt",
        "PasswordInputPrompt",
        "ToastPrompt",
        "LockScreenPreview",
        "WpDateTimeText",
        // #106–#115 R5 additional extended controls
        "ImageViewer",
        "PullToRefresh",
        "SwipeItem",
        // #116–#130 R6 Win8/WP8.1 Flyouts, Metro Controls & System Shells
        "ContentDialog",
        "Flyout",
        "MenuFlyout",
        "MenuFlyoutItem",
        "ToggleMenuFlyoutItem",
        "MenuFlyoutSeparator",
        "MenuFlyoutSubItem",
        "DatePickerFlyout",
        "TimePickerFlyout",
        "TeachingTip",
        "RepeatButton",
        "SplitButton",
        "DropDownButton",
        "RangeSlider",
        "SearchBox",
        "TimeZonePicker",
        "CalendarDatePicker",
        "PipsPager",
        "VariableSizedWrapGrid",
        "VariableSizedWrapGridItem",
        "ParallaxView",
        "SuperImage",
        "ImageCropper",
        "CharmsBar",
        "GlanceScreen",
        "SplashScreen",
        "SnapView",
        "LiveFolder",
        // #131–#142 R7 wphone.dev Absorbed Gadgets & Experience HUDs
        "CompassDial",
        "RulerPicker",
        "BatteryGauge",
        "SegmentedBar",
        "Sparkline",
        "RangeIndicatorBar",
        "AlarmRingCurtain",
        "ResetGearOverlay",
        "BarcodeScannerViewfinder",
        "AudioWaveform",
        "VoiceRecorderHud",
        "TypingIndicator",
    ];

    for name in required_components {
        let decl = format!("export declare const {name}: ((props: {name}Props) => JSX.Element);");
        assert!(ts.contains(&decl), "missing TSX component declaration {decl:?}");
    }

    for enum_name in [
        "ComboboxFilterMode",
        "HubTileSize",
        "LongListLayoutMode",
        "CustomMessageBoxResult",
        "GestureDirection",
        "PropertyEditorKind",
        "ImageTileAnimation",
        "ToastTextOrientation",
        "WpDateTimeFormat",
        "WpEra",
        "ContentDialogResult",
        "FlyoutPlacement",
        "TeachingTipPlacement",
        "PipsPagerOrientation",
        "CropAspectRatio",
        "CharmKind",
        "GlanceNightColor",
        "SnapMode",
        "SegmentedBarTone",
        "SparklineTrend",
        "ResetGearState",
        "BarcodeScanStatus",
        "RecordingState",
    ] {
        let decl = format!("export type {enum_name} =");
        assert!(ts.contains(&decl), "missing TSX enum declaration {decl:?}");
    }

    for enum_decl in [
        "export type WpEra = \"wp7\" | \"wp8\" | \"wp81\";",
        "export type ContentDialogResult = \"none\" | \"primary\" | \"secondary\";",
        "export type FlyoutPlacement = \"top\" | \"bottom\" | \"left\" | \"right\" | \"full\";",
        "export type TeachingTipPlacement = \"top\" | \"bottom\" | \"left\" | \"right\" | \"center\";",
        "export type PipsPagerOrientation = \"horizontal\" | \"vertical\";",
        "export type CropAspectRatio = \"free\" | \"square\" | \"wide16x9\" | \"portrait4x5\";",
        "export type CharmKind = \"search\" | \"share\" | \"start\" | \"devices\" | \"settings\";",
        "export type GlanceNightColor = \"default\" | \"red\" | \"green\" | \"blue\" | \"accent\";",
        "export type SnapMode = \"full\" | \"snappedLeft\" | \"snappedRight\" | \"split50\";",
        "export type SegmentedBarTone = \"accent\" | \"success\" | \"warning\" | \"destructive\" | \"info\" | \"muted\";",
        "export type SparklineTrend = \"accent\" | \"positive\" | \"negative\" | \"auto\";",
        "export type ResetGearState = \"spinning\" | \"completed\" | \"error\";",
        "export type BarcodeScanStatus = \"scanning\" | \"detected\" | \"paused\" | \"error\";",
        "export type RecordingState = \"idle\" | \"recording\" | \"paused\" | \"playback\";",
    ] {
        assert!(
            ts.contains(enum_decl),
            "missing exact TSX enum declaration `{enum_decl}`"
        );
    }

    for iface_name in [
        "SplitButtonItem",
        "TimeZoneOption",
        "CropRect",
        "GlanceNotification",
        "LiveFolderTile",
        "SegmentedBarItem",
    ] {
        let decl = format!("export interface {iface_name} ");
        assert!(
            ts.contains(&decl),
            "missing TSX interface declaration {decl:?}"
        );
    }
}

#[test]
fn wp_theme_icons_feedback_kernel_and_toasts_modules_are_exported() {
    let ts = declarations();

    for expected in [
        // WpTheme
        "export declare const WpTheme: WpThemeModule;",
        "applyTheme(mode: ThemeMode, accent?: WpAccent | null): void;",
        "setMode(mode: ThemeMode): void;",
        "setAccent(accent: WpAccent): void;",
        "setCustomAccent(hex: string): Promise<void>;",
        "setHighContrast(enabled: boolean): void;",
        "setEra(era: WpEra): void;",
        "current(): ThemeInfo;",
        "onChange(listener: (theme: ThemeInfo) => void): () => void;",
        "export type ThemeMode = \"dark\" | \"light\";",
        "export type WpEra = \"wp7\" | \"wp8\" | \"wp81\";",
        "export interface ThemeInfo {",
        // Toasts
        "export declare function toast(toast: Toast): string;",
        "export declare function dismissToast(id: string): void;",
        "export declare function dismissAllToasts(): void;",
        // WpIcons
        "export declare const WpIcons: WpIconsModule;",
        "count(): number;",
        "all(): (string)[];",
        "search(query: string): (string)[];",
        // WpFeedback
        "export declare const WpFeedback: WpFeedbackModule;",
        "playSound(sound: WpSound): void;",
        "playDtmf(digit: string): void;",
        "haptic(kind: WpHaptic): void;",
        "setEnabled(sounds: boolean, vibrate: boolean): void;",
        "ringtones(): (WpSound)[];",
        // WpKernel
        "export declare const WpKernel: WpKernelModule;",
        "apps(): (AppManifest)[];",
        "installedApps(): (AppManifest)[];",
        "install(id: string): boolean;",
        "uninstall(id: string): boolean;",
        "launch(id: string, args?: string | null): RunningApp;",
        "goHome(): void;",
        "goBack(): boolean;",
        "running(): (RunningApp)[];",
        "backstack(): (string)[];",
        "getSetting(key: string): string | null;",
        "setSetting(key: string, val: string): void;",
        "pushTileUpdate(id: string, update: LiveTileUpdate): boolean;",
        "notify(item: NotificationItem): string;",
        "vfsList(dir: string): (VfsEntry)[];",
        "vfsRead(path: string): string;",
        "vfsWrite(path: string, mime: string, text: string): VfsEntry;",
        "vfsMkdir(dir: string): VfsEntry;",
        "vfsRemove(path: string): void;",
        "vfsUsage(): StorageUsage;",
    ] {
        assert!(ts.contains(expected), "missing module export `{expected}`");
    }

    for accent in WpAccent::ALL {
        let quoted = format!("\"{}\"", accent.js_name());
        assert!(
            ts.contains(&quoted),
            "missing WpAccent variant {quoted} in .d.ts"
        );
    }

    assert!(
        ts.contains("export type WpSound ="),
        "missing WpSound type declaration in .d.ts"
    );
    for &ringtone in builtin_ringtones() {
        let quoted = format!("\"{}\"", ringtone.js_name());
        assert!(
            ts.contains(&quoted),
            "missing WpSound classic ringtone variant {quoted} in .d.ts"
        );
    }

    assert_eq!(WpFeedback::ringtones().as_slice(), builtin_ringtones());
    for tone in WpFeedback::ringtones() {
        let quoted = format!("\"{}\"", tone.js_name());
        assert!(
            ts.contains(&quoted),
            "ringtone {quoted} returned by WpFeedback::ringtones() missing from WpSound in .d.ts"
        );
    }
}

#[test]
fn controls_md_rows_1_to_142_are_present_and_exported() {
    let ts = declarations();
    let md_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTROLS.md");
    let md = fs::read_to_string(&md_path).expect("failed to read CONTROLS.md");

    let mut seen_numbers = HashSet::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('|').map(str::trim).collect();
        if cols.len() < 11 {
            continue;
        }
        let Ok(num) = cols[1].parse::<u32>() else {
            continue;
        };
        assert!(
            seen_numbers.insert(num),
            "duplicate control row #{num} in CONTROLS.md"
        );

        let exports_col = cols[3];
        // Verify every explicit non-wildcard, non-alias backticked identifier in column 3 is exported in `.d.ts`.
        let mut rest = exports_col;
        while let Some(start) = rest.find('`') {
            let after_start = &rest[start + 1..];
            let Some(end) = after_start.find('`') else {
                break;
            };
            let sym = after_start[..end].trim();
            let before_tick = &rest[..start];
            let after_tick = &after_start[end + 1..];
            rest = after_tick;

            if sym.is_empty()
                || sym.contains('*')
                || sym.contains(' ')
                || sym == "chart"
                || sym == "toast"
                || sym == "Router"
                || sym == "WpShellRouter"
            {
                continue;
            }
            // Skip explicit Rust-only alias notes like `(`HyperlinkButton` Rust alias)`
            let trailing_ctx = after_tick.trim_start();
            if before_tick.ends_with('(')
                && (trailing_ctx.starts_with("Rust alias") || trailing_ctx.starts_with("alias"))
            {
                continue;
            }

            let is_exported = if sym == "Toasts" {
                ts.contains("export declare function toast(")
            } else {
                ts.contains(&format!("export declare const {sym}:"))
                    || ts.contains(&format!("export type {sym} ="))
                    || ts.contains(&format!("export interface {sym} "))
            };
            assert!(
                is_exported,
                "CONTROLS.md row #{num} references `{sym}`, which is missing from generated .d.ts"
            );
        }
    }

    for n in 1..=142 {
        assert!(
            seen_numbers.contains(&n),
            "CONTROLS.md is missing control row #{n}"
        );
    }
}

#[test]
fn icon_name_variants_cover_all_1260_windows_icons_svgs() {
    let ts = declarations();
    let svg_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("thirdparty/Windows-Phone-Design/Guides/github-resources/WindowsIcons/WindowsPhone/svg");
    let has_windows_icons_repo = svg_dir.is_dir();

    assert!(
        IconName::ALL.len() >= 1260,
        "expected >= 1260 WindowsIcons variants, got {}",
        IconName::ALL.len()
    );

    let mut covered_sources = HashSet::new();
    for icon in IconName::ALL {
        assert_eq!(icon.js_name(), icon.name());
        assert!(
            ts.contains(&format!("\"{}\"", icon.js_name())),
            "IconName variant `{}` missing from TSX declarations",
            icon.js_name()
        );

        let src = icon.source_file();
        assert!(
            src.starts_with("appbar.") && src.ends_with(".svg"),
            "unexpected WindowsIcons filename `{src}` for {:?}",
            icon
        );
        covered_sources.insert(src);

        let body = icon.body();
        assert!(!body.is_empty(), "empty SVG body for {:?}", icon);
        assert!(
            body.contains("currentColor"),
            "SVG body for {:?} does not use currentColor",
            icon
        );

        if has_windows_icons_repo {
            let file_path = svg_dir.join(src);
            assert!(
                file_path.is_file(),
                "WindowsIcons file `{}` missing at {}",
                src,
                file_path.display()
            );
        }
    }

    assert_eq!(
        covered_sources.len(),
        1260,
        "expected all 1,260 distinct appbar.*.svg sources covered, got {}",
        covered_sources.len()
    );

    if has_windows_icons_repo {
        let mut disk_svgs = Vec::new();
        for entry in fs::read_dir(&svg_dir).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            if name.ends_with(".svg") {
                disk_svgs.push(name);
            }
        }
        assert_eq!(disk_svgs.len(), 1260);
        for file_name in disk_svgs {
            assert!(
                covered_sources.contains(file_name.as_str()),
                "WindowsIcons SVG `{file_name}` is not covered by IconName::ALL"
            );
        }
    }
}

#[test]
fn recurring_days_and_relative_time_match_wptoolkit_specs() {
    assert_eq!(nsh_wpui::summarize_days_of_week(&[]), "only once");
    assert_eq!(
        nsh_wpui::summarize_days_of_week(&[
            "Monday".into(),
            "Tuesday".into(),
            "Wednesday".into(),
            "Thursday".into(),
            "Friday".into(),
        ]),
        "weekdays"
    );
    assert_eq!(
        nsh_wpui::summarize_days_of_week(&["Saturday".into(), "Sunday".into()]),
        "weekends"
    );
    assert_eq!(
        nsh_wpui::summarize_days_of_week(&[
            "Sunday".into(),
            "Monday".into(),
            "Tuesday".into(),
            "Wednesday".into(),
            "Thursday".into(),
            "Friday".into(),
            "Saturday".into(),
        ]),
        "every day"
    );
    assert_eq!(
        nsh_wpui::summarize_days_of_week(&["Friday".into(), "Monday".into(), "Wednesday".into()]),
        "Mon, Wed, Fri"
    );
    assert_eq!(nsh_wpui::format_wp_relative_time(30), "just now");
    assert_eq!(nsh_wpui::format_wp_relative_time(65), "about a minute ago");
    assert_eq!(nsh_wpui::format_wp_relative_time(1380), "23 minutes ago");
    assert_eq!(nsh_wpui::format_wp_relative_time(90_000), "yesterday");
}
