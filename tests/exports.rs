//! Acceptance tests for `#[native_module("nsh-wpui")]` TSX exports, `.d.ts`
//! declaration completeness, documentation coverage, and `WindowsIcons` parity.

use std::path::Path;

use nsh_core::element::PropEnum;
use nsh_wpui::{IconName, WpAccent};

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

    // Every component family #1–#53 in CONTROLS.md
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
        // #29 Panorama
        "Panorama",
        "PanoramaSection",
        // #30 Pivot
        "Pivot",
        "PivotItem",
        // #31 ApplicationBar
        "ApplicationBar",
        "AppBarButton",
        "AppBarMenuItem",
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
    ];

    for name in required_components {
        let decl = format!("export declare const {name}: ((props: {name}Props) => JSX.Element);");
        assert!(ts.contains(&decl), "missing TSX component declaration {decl:?}");
    }
}

#[test]
fn wp_theme_and_toasts_modules_are_exported() {
    let ts = declarations();

    for expected in [
        "export declare const WpTheme: WpThemeModule;",
        "applyTheme(mode: ThemeMode, accent?: WpAccent | null): void;",
        "setMode(mode: ThemeMode): void;",
        "setAccent(accent: WpAccent): void;",
        "setCustomAccent(hex: string): Promise<void>;",
        "current(): ThemeInfo;",
        "onChange(listener: (theme: ThemeInfo) => void): () => void;",
        "export type ThemeMode = \"dark\" | \"light\";",
        "export interface ThemeInfo {",
        "export declare function toast(toast: Toast): string;",
        "export declare function dismissToast(id: string): void;",
        "export declare function dismissAllToasts(): void;",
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
}

#[test]
fn icon_name_variants_match_windows_icons_definitions() {
    let ts = declarations();
    let svg_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("thirdparty/Windows-Phone-Design/Guides/github-resources/WindowsIcons/WindowsPhone/svg");
    let has_windows_icons_repo = svg_dir.is_dir();

    assert!(
        IconName::ALL.len() >= 100,
        "expected >= 100 WindowsIcons variants, got {}",
        IconName::ALL.len()
    );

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
}
