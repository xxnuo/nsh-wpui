export type Locale = "en" | "zh";

export interface UiStrings {
  navHome: string;
  navGallery: string;
  navDocs: string;
  navThemes: string;
  searchPlaceholder: string;
  searchTrigger: string;
  themeDark: string;
  themeLight: string;
  accentPickerTitle: string;
  wp8Accents: string;
  wp7Accents: string;
  customHex: string;
  apply: string;
  invalidHex: string;
  copy: string;
  copied: string;
  heroKicker: string;
  heroTitle: string;
  heroLead: string;
  peekTitle: string;
  peekControlFamilies: string;
  peekBuiltinApps: string;
  peekIcons: string;
  peekAccents: string;
  ctaGallery: string;
  ctaDocs: string;
  ctaThemes: string;
  ctaGithub: string;
  featuresTitle: string;
  installTitle: string;
  installLead: string;
  livePreviewTitle: string;
  livePreviewLead: string;
  viewportPhone: string;
  viewportLandscape: string;
  viewportTablet: string;
  viewportFill: string;
  fullscreenGallery: string;
  openRawGallery: string;
  galleryFallbackTitle: string;
  galleryFallbackBody: string;
  galleryFallbackCmd: string;
  galleryKicker: string;
  galleryHeading: string;
  shortcutsTitle: string;
  shortcutBackForward: string;
  shortcutTheme: string;
  shortcutLang: string;
  shortcutGrid: string;
  shortcutEsc: string;
  docsKicker: string;
  docsGuides: string;
  docsComponents: string;
  docsFilter: string;
  docsOnThisPage: string;
  docsOpenGallery: string;
  docsPrev: string;
  docsNext: string;
  docsEmptyTitle: string;
  docsEmptyBody: string;
  docsFallbackLocale: string;
  docsNoMatches: string;
  themesKicker: string;
  themesTitle: string;
  themesLead: string;
  themesPreview: string;
  themesContrast: string;
  themesExport: string;
  themesActiveMode: string;
  themesActiveAccent: string;
  themesOnAccent: string;
  themesVsBg: string;
  themesOnAccentContrast: string;
  searchModalTitle: string;
  searchNoResults: string;
  searchRoutes: string;
  searchDocs: string;
  searchEscHint: string;
  footerMeta: string;
  llmsIndex: string;
  tileDocs: string;
  tileDocsDesc: string;
  tileCatalog: string;
  tileCatalogDesc: string;
  tileThemes: string;
  tileThemesDesc: string;
  tileOs: string;
  tileOsDesc: string;
  tileI18n: string;
  tileI18nDesc: string;
  tileLlms: string;
  tileLlmsDesc: string;
}

const EN: UiStrings = {
  navHome: "home",
  navGallery: "gallery",
  navDocs: "docs",
  navThemes: "themes",
  searchPlaceholder: "Search docs, controls, routes...",
  searchTrigger: "Search",
  themeDark: "Dark",
  themeLight: "Light",
  accentPickerTitle: "WP8 ACCENT",
  wp8Accents: "Windows Phone 8 Accents (20)",
  wp7Accents: "Windows Phone 7 Classic (10)",
  customHex: "Custom Hex",
  apply: "Apply",
  invalidHex: "Expected #RGB or #RRGGBB",
  copy: "Copy",
  copied: "Copied",
  heroKicker: "WINDOWS PHONE 7/8 · METRO UI FOR NSH",
  heroTitle: "nsh-wpui",
  heroLead:
    "Authentic Windows Phone 7/8 Metro UI design language and a complete 21-app OS shell for NSH. Rust-first with generated TSX bindings, OLED dark & light themes, 1,263 WindowsIcons, and native motion.",
  peekTitle: "metro ui",
  peekControlFamilies: "control families",
  peekBuiltinApps: "built-in WP apps",
  peekIcons: "WindowsIcons glyphs",
  peekAccents: "official WP8 accents",
  ctaGallery: "Open Live Gallery",
  ctaDocs: "Read Docs",
  ctaThemes: "Theme Studio",
  ctaGithub: "GitHub",
  featuresTitle: "highlights",
  installTitle: "install",
  installLead: "Add nsh-wpui to a Rust workspace or an NSH TSX application.",
  livePreviewTitle: "live gallery",
  livePreviewLead: "Compiled directly to WebAssembly with NSH. Try Metro UI controls, Panorama, and the full 21-app OS shell.",
  viewportPhone: "Phone 420x820",
  viewportLandscape: "Landscape 820x420",
  viewportTablet: "Tablet 768x900",
  viewportFill: "Desktop Fill",
  fullscreenGallery: "Fullscreen",
  openRawGallery: "Open raw gallery",
  galleryFallbackTitle: "WASM Gallery bundle not found locally",
  galleryFallbackBody:
    "This preview does not include public/gallery/index.html yet. GitHub Pages builds and publishes it automatically via CI, or build locally with:",
  galleryFallbackCmd: "bash scripts/build-gallery.sh website/public/gallery",
  galleryKicker: "INTERACTIVE WASM STUDIO",
  galleryHeading: "gallery",
  shortcutsTitle: "keyboard shortcuts",
  shortcutBackForward: "Navigate back / forward",
  shortcutTheme: "Toggle dark / light theme",
  shortcutLang: "Switch EN / 中文 language",
  shortcutGrid: "Toggle 25px Metro grid",
  shortcutEsc: "Dismiss open HUD / go back",
  docsKicker: "DOCUMENTATION",
  docsGuides: "GUIDES",
  docsComponents: "COMPONENTS",
  docsFilter: "Filter docs...",
  docsOnThisPage: "ON THIS PAGE",
  docsOpenGallery: "Open in Live Gallery",
  docsPrev: "previous",
  docsNext: "next",
  docsEmptyTitle: "Documentation pages not loaded",
  docsEmptyBody:
    "Markdown sources from docs/{en,zh}/{guides,components}/*.md are discovered automatically at build time. Merge the docs branches or add pages under docs/ to populate this reader.",
  docsFallbackLocale: "Showing English fallback — localized page not yet available.",
  docsNoMatches: "No matching documents.",
  themesKicker: "METRO UI THEME STUDIO",
  themesTitle: "themes",
  themesLead:
    "Preview all 20 official Windows Phone 8 accents, 10 classic WP7 accents, or any custom hex value on OLED dark (#000000) and pure white (#FFFFFF) surfaces.",
  themesPreview: "live preview",
  themesContrast: "wcag contrast",
  themesExport: "export",
  themesActiveMode: "MODE",
  themesActiveAccent: "ACCENT",
  themesOnAccent: "ON ACCENT",
  themesVsBg: "Accent / Background",
  themesOnAccentContrast: "On-Accent / Accent",
  searchModalTitle: "QUICK SEARCH",
  searchNoResults: "No matching results found.",
  searchRoutes: "PAGES",
  searchDocs: "DOCUMENTATION",
  searchEscHint: "ESC to close",
  footerMeta: "0px corners · 2px borders · 3px accent bars · Segoe WP / Open Sans",
  llmsIndex: "llms.txt",
  tileDocs: "docs",
  tileDocsDesc: "Bilingual guides & API reference with Rust/TSX dual code tabs",
  tileCatalog: "components",
  tileCatalogDesc: "53 Metro UI control families calibrated to original XAML templates",
  tileThemes: "themes",
  tileThemesDesc: "20 WP8 + 10 WP7 accents, OLED dark/light, live JSON export",
  tileOs: "os shell",
  tileOsDesc: "Start screen, Action Center, Lock Screen & 21 built-in apps",
  tileI18n: "i18n",
  tileI18nDesc: "Native EN/中文 locale switching, RTL mirroring & date formats",
  tileLlms: "llms.txt",
  tileLlmsDesc: "Concise index & full reference bundle for coding agents",
};

const ZH: UiStrings = {
  navHome: "首页",
  navGallery: "演示",
  navDocs: "文档",
  navThemes: "主题",
  searchPlaceholder: "搜索文档、组件、页面...",
  searchTrigger: "搜索",
  themeDark: "深色",
  themeLight: "浅色",
  accentPickerTitle: "WP8 主题色",
  wp8Accents: "Windows Phone 8 主题色 (20)",
  wp7Accents: "Windows Phone 7 经典主题色 (10)",
  customHex: "自定义色值",
  apply: "应用",
  invalidHex: "请输入 #RGB 或 #RRGGBB",
  copy: "复制",
  copied: "已复制",
  heroKicker: "面向 NSH 的 WINDOWS PHONE 7/8 · METRO UI",
  heroTitle: "nsh-wpui",
  heroLead:
    "原汁原味的 Windows Phone 7/8 Metro UI 设计语言与包含 21 个内置应用的完整系统壳。以 Rust 为核心并提供 TSX 绑定，支持真 OLED 深色/浅色主题、1,263 个 WindowsIcons 与原生动效。",
  peekTitle: "metro ui",
  peekControlFamilies: "组控件家族",
  peekBuiltinApps: "个内置 WP 应用",
  peekIcons: "个 WindowsIcons 图标",
  peekAccents: "款官方 WP8 主题色",
  ctaGallery: "打开在线演示",
  ctaDocs: "阅读文档",
  ctaThemes: "主题工坊",
  ctaGithub: "GitHub",
  featuresTitle: "特性",
  installTitle: "安装",
  installLead: "将 nsh-wpui 接入 Rust 工程或 NSH TSX 应用。",
  livePreviewTitle: "在线演示",
  livePreviewLead: "通过 NSH 直接编译为 WebAssembly，交互体验 Metro UI 控件库、Panorama 与完整系统壳。",
  viewportPhone: "手机 420x820",
  viewportLandscape: "横屏 820x420",
  viewportTablet: "平板 768x900",
  viewportFill: "桌面铺满",
  fullscreenGallery: "全屏查看",
  openRawGallery: "打开原始演示页",
  galleryFallbackTitle: "本地未检测到 WASM 演示包",
  galleryFallbackBody:
    "当前构建未包含 public/gallery/index.html。GitHub Pages 会通过 CI 自动打包发布；本地可执行以下命令生成：",
  galleryFallbackCmd: "bash scripts/build-gallery.sh website/public/gallery",
  galleryKicker: "交互式 WASM 演示工坊",
  galleryHeading: "演示",
  shortcutsTitle: "快捷键",
  shortcutBackForward: "后退 / 前进",
  shortcutTheme: "切换深色 / 浅色主题",
  shortcutLang: "切换 EN / 中文语言",
  shortcutGrid: "开关 25px Metro 网格",
  shortcutEsc: "关闭浮层 / 返回",
  docsKicker: "文档",
  docsGuides: "指南",
  docsComponents: "组件",
  docsFilter: "筛选文档...",
  docsOnThisPage: "本页目录",
  docsOpenGallery: "在演示中打开",
  docsPrev: "上一篇",
  docsNext: "下一篇",
  docsEmptyTitle: "尚未加载文档文件",
  docsEmptyBody:
    "构建时会自动扫描 docs/{en,zh}/{guides,components}/*.md。合并文档分支或在 docs/ 下添加 Markdown 页面后即可渲染。",
  docsFallbackLocale: "当前显示英文回退版本，中文文档尚未合入。",
  docsNoMatches: "无匹配文档。",
  themesKicker: "METRO UI 主题与配色工坊",
  themesTitle: "主题",
  themesLead:
    "在纯黑 OLED 深色 (#000000) 与纯白浅色 (#FFFFFF) 画布上实时预览 20 款 WP8 官方主题色、10 款 WP7 经典色及自定义十六进制色值。",
  themesPreview: "实时预览",
  themesContrast: "WCAG 对比度",
  themesExport: "导出配置",
  themesActiveMode: "模式",
  themesActiveAccent: "主题色",
  themesOnAccent: "前景字色",
  themesVsBg: "主题色 / 背景",
  themesOnAccentContrast: "前景字色 / 主题色",
  searchModalTitle: "快速搜索",
  searchNoResults: "未找到匹配结果。",
  searchRoutes: "页面",
  searchDocs: "文档",
  searchEscHint: "按 ESC 关闭",
  footerMeta: "0px 直角 · 2px 边框 · 3px 强调条 · Segoe WP / Open Sans",
  llmsIndex: "llms.txt",
  tileDocs: "文档",
  tileDocsDesc: "中英双语指南与 API 参考，Rust/TSX 代码双标签自动切换",
  tileCatalog: "组件库",
  tileCatalogDesc: "53 组 Metro UI 控件，对齐原生 XAML 模板",
  tileThemes: "主题工坊",
  tileThemesDesc: "20 款 WP8 + 10 款 WP7 主题色，一键导出 JSON/代码",
  tileOs: "系统壳",
  tileOsDesc: "开始屏幕、操作中心、锁屏与 21 个内置应用",
  tileI18n: "国际化",
  tileI18nDesc: "原生中英切换、RTL 镜像与日期数字格式",
  tileLlms: "llms.txt",
  tileLlmsDesc: "面向 AI 编程助手的精简索引与完整参考包",
};

export function getStrings(locale: Locale): UiStrings {
  return locale === "zh" ? ZH : EN;
}
