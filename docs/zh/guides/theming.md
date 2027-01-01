---
title: "主题与强调色"
description: "OLED 深色与纯白浅色极性、高对比度黑/白模式、WpEra 时代预设（WP7/WP8/WP8.1）、20 个官方 WP8 强调色、10 个经典 WP7 强调色、自定义十六进制强调色、ThemeScope、响应式令牌与 themes/wpui.json。"
section: guides
order: 3
---

`nsh-wpui` 的所有界面均由统一的语义色板驱动：以真 OLED 深色（`#000000`）与纯白浅色（`#FFFFFF`）为基底，叠加单一 Windows Phone 强调色（`PhoneAccentBrush`）。

## 主题极性（`ThemeMode`）

`ThemeMode` 定义两套高对比度基础色板（`src/theme.rs`）：

| 令牌 | `ThemeMode::Dark`（默认） | `ThemeMode::Light` | 语义角色 |
| --- | --- | --- | --- |
| `background` | `#000000` | `#FFFFFF` | `PhoneBackgroundBrush` |
| `surface` | `#1A1A1A` | `#F2F2F2` | 次级磁贴与抬升表面 |
| `inset` | `#282828` | `#E2E2E2` | 轨道、骨架屏与凹陷底槽 |
| `chrome` | `#1F1F1F` | `#E6E6E6` | `PhoneChromeBrush`（`ApplicationBar`、`Dialog`、`StatusBar`） |
| `foreground` | `#FFFFFF` | `#000000` | `PhoneForegroundBrush` |
| `subtle` | `#FFFFFFAD` | `#0000009E` | `PhoneSubtleBrush` 辅助说明文案 |
| `dim` | `#FFFFFF5C` | `#00000057` | 非激活 Pivot 标题与占位符 |
| `disabled` | `foreground` @ 40% | `foreground` @ 40% | `PhoneDisabledBrush` |
| `contrast-bg` | `#FFFFFF` | `#000000` | `PhoneContrastBackgroundBrush` |
| `contrast-fg` | `#000000` | `#FFFFFF` | `PhoneContrastForegroundBrush` |
| `border` | `#FFFFFF38` | `#00000033` | `1px` 细分隔线 |
| `control-border` | `#FFFFFF` | `#000000` | 高对比度 `2px` 控件描边 |
| `input-bg` | `#FFFFFF` | `#FFFFFF` | 聚焦态输入框背景（搭配 `3px` Accent 聚焦框） |
| `input-idle` | `#FFFFFFD6` | `#00000014` | 常态输入框填充（Dark 模式为 WP7/8 浅灰实心块） |
| `input-idle-border` | `#00000000` | `#0000009E` | 常态输入框边框 |
| `input-fg` | `#000000` | `#000000` | 输入框文字颜色（深浅模式均为纯黑） |
| `danger` | `#E51400` | `#E51400` | 官方 WP7/8 危险操作与校验错误色 |
| `warning` | `#F09609` | `#F09609` | 官方 WP7/8 警告语义色 |
| `success` | `#339933` | `#339933` | 官方 WP7/8 成功语义色 |
| `info` | `#1BA1E2` | `#1BA1E2` | 官方 WP7/8 提示信息语义色 |
| `scrim` | `#000000AD` | `#FFFFFFB8` | `PhoneSemitransparentBrush` 模态遮罩 |

> **WP7/8 Dark 模式输入框与语义色板规范**：在 `ThemeMode::Dark` 下，输入框闲置态为半透明浅灰实心块（`#FFFFFFD6`、无外描边、纯黑字 `#000000`），聚焦时切换为纯白底（`#FFFFFF`）+ 纯黑字（`#000000`）+ `3px`（`tokens::ACCENT_BAR`）Accent 聚焦边框。深浅模式统一使用官方 WP7/8 语义色板：`danger #E51400`、`warning #F09609`、`success #339933`、`info #1BA1E2`。

## 20 个官方 Windows Phone 8 强调色（`WpAccent`）

全部 20 个官方 WP8 强调色预设收录于 `WpAccent::ALL`（默认为 `WpAccent::Cyan`）：

| 枚举变体 | TSX 名称 | 色值 | 枚举变体 | TSX 名称 | 色值 |
| --- | --- | --- | --- | --- | --- |
| `WpAccent::Lime` | `"lime"` | `#A4C400` | `WpAccent::Crimson` | `"crimson"` | `#A20025` |
| `WpAccent::Green` | `"green"` | `#60A917` | `WpAccent::Red` | `"red"` | `#E51400` |
| `WpAccent::Emerald` | `"emerald"` | `#008A00` | `WpAccent::Orange` | `"orange"` | `#FA6800` |
| `WpAccent::Teal` | `"teal"` | `#00ABA9` | `WpAccent::Amber` | `"amber"` | `#F0A30A` |
| `WpAccent::Cyan` | `"cyan"` | `#1BA1E2` | `WpAccent::Yellow` | `"yellow"` | `#E3C800` |
| `WpAccent::Cobalt` | `"cobalt"` | `#0050EF` | `WpAccent::Brown` | `"brown"` | `#825A2C` |
| `WpAccent::Indigo` | `"indigo"` | `#6A00FF` | `WpAccent::Olive` | `"olive"` | `#6D8764` |
| `WpAccent::Violet` | `"violet"` | `#AA00FF` | `WpAccent::Steel` | `"steel"` | `#647687` |
| `WpAccent::Pink` | `"pink"` | `#F472D0` | `WpAccent::Mauve` | `"mauve"` | `#76608A` |
| `WpAccent::Magenta` | `"magenta"` | `#D80073` | `WpAccent::Taupe` | `"taupe"` | `#87794E` |

每个 `WpAccent` 均提供 `.rgb_u32()`、`.hex()`、`.name()` 与 `.hsla()` 方法。

## 10 个经典 Windows Phone 7 强调色（`Wp7Accent`）

全部 10 个经典 WP7 强调色通过 `Wp7Accent::ALL` 与常量 `WP7_ACCENTS`（`&[(&str, &str, u32)]`）暴露：

| 枚举变体 | 名称 | 色值 | 枚举变体 | 名称 | 色值 |
| --- | --- | --- | --- | --- | --- |
| `Wp7Accent::Purple` | `"purple"` | `#A200FF` | `Wp7Accent::Orange` | `"orange"` | `#F09609` |
| `Wp7Accent::Lime` | `"lime"` | `#8CBF26` | `Wp7Accent::Magenta` | `"magenta"` | `#FF0097` |
| `Wp7Accent::Blue` | `"blue"` | `#1BA1E2` | `Wp7Accent::Pink` | `"pink"` | `#E671B8` |
| `Wp7Accent::Teal` | `"teal"` | `#00ABA9` | `Wp7Accent::Red` | `"red"` | `#E51400` |
| `Wp7Accent::Green` | `"green"` | `#339933` | `Wp7Accent::Brown` | `"brown"` | `#996600` |

使用 `Theme::with_wp7_accent(mode, Wp7Accent::Magenta).apply()` 应用 WP7 强调色。

## 自定义十六进制强调色与派生色阶

可在运行时注入任意 `#RGB` 或 `#RRGGBB` 强调色。`parse_hex_color` 会严格校验格式（非法输入返回 `Err(ThemeError::InvalidHex(_))`），随后自动派生三个伴随画刷：

- `derive_accent_dark(accent)`：sRGB 亮度下调 `-25%`，用于按压/悬停态。
- `derive_accent_light(accent)`：sRGB 提亮 `+30%`，用于高亮态。
- `on_accent_for(accent)`：当 WCAG 2.1 `relative_luminance(accent) > 0.35`（如 `Yellow`、`Lime`、`Amber`、`Pink` 或较亮的自定义色值）时自动选用 `#000000`，否则选用 `#FFFFFF`。

```rust
use nsh_wpui::{Theme, ThemeMode, Wp7Accent, WpAccent};

// 预设构造
Theme::default().apply();                          // 深色 + Cyan
Theme::dark(WpAccent::Emerald).apply();
Theme::light(WpAccent::Magenta).apply();
Theme::with_wp7_accent(ThemeMode::Dark, Wp7Accent::Orange).apply();

// 自定义十六进制强调色
Theme::with_accent_hex(ThemeMode::Dark, "#22C55E")?.apply();

// 全局增量切换
nsh_wpui::set_mode(ThemeMode::Light);
nsh_wpui::set_accent(WpAccent::Cobalt);
nsh_wpui::set_custom_accent("#FF5500")?;
nsh_wpui::set_high_contrast(true);
nsh_wpui::set_era(WpEra::Wp81);

// 监听全局主题变更
let stop = nsh_wpui::on_theme_change(|theme| {
    log::info!(
        "theme changed: {:?} {} hc={} era={:?}",
        theme.mode(),
        theme.accent_name(),
        theme.is_high_contrast(),
        theme.era()
    );
});
```

```tsx
import { WpTheme } from "nsh-wpui";

WpTheme.applyTheme("dark", "cyan");
WpTheme.setMode("light");
WpTheme.setAccent("emerald");
WpTheme.setHighContrast(true);
WpTheme.setEra("wp81");

// 十六进制非法时抛出 JS TypeError
await WpTheme.setCustomAccent("#22C55E");

// 读取当前快照：{ mode, accentName, accentHex, onAccentHex, highContrast, era }
const info = WpTheme.current();

// 调用返回的 stop 函数取消订阅
const stop = WpTheme.onChange((theme) => {
  console.log(theme.mode, theme.accentName, theme.highContrast, theme.era);
});
stop();
```

## 高对比度模式（黑 / 白）

Windows Phone 无障碍高对比度模式将所有表面收敛为纯黑 `#000000` 或纯白 `#FFFFFF`，强制使用高对比度 `2px` 描边与 WCAG AAA 前景/强调色组合：

- **`Theme::high_contrast_black()`**（`Dark` + `high_contrast = true`）：`#000000` 背景/表面/Chrome、`#FFFFFF` 前景与描边、`#FFFF00` 强调色（`#000000` 反色字）、`#3FF23F` 次级/禁用/成功色、`#FF4040` 危险色、`#1AEBFF` 信息色。
- **`Theme::high_contrast_white()`**（`Light` + `high_contrast = true`）：`#FFFFFF` 背景/表面/Chrome、`#000000` 前景与描边、`#00009F` 强调色（`#FFFFFF` 反色字）、`#600000` 次级/禁用色、`#A00000` 危险色、`#006000` 成功色。
- **全局开关**：Rust 调用 `nsh_wpui::set_high_contrast(true)` / `nsh_wpui::high_contrast()`（或 `Theme::with_high_contrast(bool)`）；TSX 调用 `WpTheme.setHighContrast(enabled)`。
- **子树覆盖**：在 `ThemeScope` 上传入 `high_contrast(Some(true))`（Rust）或 `highContrast={true}`（TSX），外层容器会自动绘制局部背景与前景。

```rust
use nsh_wpui::{Theme, set_high_contrast};

Theme::high_contrast_black().apply();
Theme::high_contrast_white().apply();
set_high_contrast(false); // 恢复当前极性与强调色板
```

## Windows Phone 时代预设（`WpEra`）

`WpEra` 用于切换三代 Windows Phone 的开始屏幕磁贴密度、磁贴能力特性与 Panorama 主标题比例：

| 枚举变体 | TSX 值 | 开始屏幕列数 | Panorama 标题 | 磁贴能力特性 |
| --- | --- | --- | --- | --- |
| `WpEra::Wp7` | `"wp7"` | `2` | `72pt` | 仅支持 Medium 与 Wide 实色磁贴、10 个经典 WP7 强调色 |
| `WpEra::Wp8` | `"wp8"` | `4` | `96pt` | 支持 Small（`1×1`）、Medium（`2×2`）、Wide（`4×2`）实色磁贴、20 个强调色 |
| `WpEra::Wp81`（默认） | `"wp81"` | `6` | `96pt` | 支持 Small/Medium/Wide/Large（`4×4`）、透明磁贴、Live Folder、Action Center |

`WpEra` 提供 `.start_columns()`、`.supports_transparent_tiles()`、`.supports_small_tiles()`、`.supports_large_tiles()`、`.supports_live_folders()`、`.panorama_title_size()` 与 `.default_accent()` 辅助方法。可通过 `nsh_wpui::set_era(WpEra::Wp8)` / `nsh_wpui::active_era()`、`Theme::with_era(era)` 或 TSX `WpTheme.setEra("wp8")` 全局切换，也可在 `ThemeScope` 中通过 `era` 局部覆盖。

## 子树局部覆盖（`ThemeScope`）

使用 `ThemeScope`（或在 Rust 中无额外包裹容器地调用 `provide_theme_scope` / `provide_theme_scope_with` / `provide_theme_scope_full`）可为单个子树覆盖 `mode`、`accent`、`accent_hex`（`accentHex`）、`high_contrast`（`highContrast`）、`era` 或自定义 `tokens`，不会污染全局令牌或兄弟节点。

- `surface`：省略（`None`）时，一旦指定了 `mode` 或 `high_contrast`，外层 `view()` 会自动绘制自身的 `background` 与 `foreground`；也可显式传入 `true` / `false`。
- `tokens`（`ScopeTokens`）：支持色值字符串（`"#008A00"`）、长度或数值（`"0px"`、`12`），以及 `{ light, dark }` 成对定义。

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ScopeTokens, ThemeMode, WpAccent, WpEra};

#[component]
pub fn DualPreview() -> impl IntoElement {
    let custom = ScopeTokens::new()
        .set("surface", "#121212")
        .set_light_dark("border", "#00000044", "#FFFFFF44");

    view()
        .gap(px(12.0))
        .child(
            wp::theme_scope()
                .mode(ThemeMode::Light)
                .accent(WpAccent::Magenta)
                .era(WpEra::Wp8)
                .tokens(custom)
                .child(wp::button("light magenta").primary()),
        )
        .child(
            wp::theme_scope()
                .mode(ThemeMode::Dark)
                .high_contrast(true)
                .child(wp::button("high contrast").primary()),
        )
}
```

```tsx
import { Button, ThemeScope } from "nsh-wpui";

export function DualPreview() {
  return (
    <view className="gap-3">
      <ThemeScope
        mode="light"
        accent="magenta"
        era="wp8"
        tokens={{ surface: "#121212", border: { light: "#00000044", dark: "#FFFFFF44" } }}
      >
        <Button label="light magenta" variant="primary" />
      </ThemeScope>
      <ThemeScope mode="dark" highContrast={true}>
        <Button label="high contrast" variant="primary" />
      </ThemeScope>
      <ThemeScope accentHex="#00CC99" surface={false}>
        <Button label="custom hex" variant="primary" />
      </ThemeScope>
    </view>
  );
}
```

在不需要额外包裹节点的 Rust 组件内，直接调用 `provide_theme_scope(tokens)`、`provide_theme_scope_with(mode, accent, accent_hex, tokens)` 或 `provide_theme_scope_full(mode, accent, accent_hex, high_contrast, era, tokens)`，它会返回 `WpThemeHandle`。

## 响应式令牌与 `scoped_theme()`

在 Rust 组件同步构建样式时，可通过 `nsh_wpui::tokens::*` 读取语义色（如 `tokens::background()`、`tokens::accent()`、`tokens::control_border()`）。

在响应式闭包（如 `.bg(move || ...)`、`.border_color(move || ...)`）内部，请先在组件函数体同步捕获 `let t = nsh_wpui::scoped_theme();`，再从 `t` 读取颜色，确保外层 `ThemeScope` 覆盖能够实时响应：

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, WpColorRole, tokens};

#[component]
pub fn ScopedCard() -> impl IntoElement {
    let t = wp::scoped_theme();

    view()
        .p(px(tokens::SPACE_4))
        .border(px(tokens::BORDER))
        .bg(move || t.surface())
        .border_color(move || tokens::in_scope(t, WpColorRole::Accent))
        .child(wp::body("自动响应外层 ThemeScope"))
}
```

`tokens` 同时导出 Metro 几何、间距、字号与动效常量（`RADIUS`、`BORDER`、`ACCENT_BAR`、`HAIRLINE`、`SPACE_1`..`SPACE_6`、`TOUCH_TARGET`、`STATUSBAR_H`、`APPBAR_H`、`APPBAR_MINI_H`、`TYPE_*`、`DURATION_*`、`PRESS_SCALE`），以及映射到主题角色的 `tokens::classes::*` Tailwind 工具类常量。

## `themes/wpui.json`

仓库根目录提供完整的 NSH `cssVars` 主题文件 `themes/wpui.json`：

- `theme`：`"radius": "0rem"`、`"font-sans"`（`Segoe WP` 优先于内置 `Open Sans` + CJK 字体栈）与 `"font-mono"`。
- `light` 与 `dark`：涵盖全部标准 NSH/shadcn 角色（`background`、`foreground`、`card`、`popover`、`primary`、`secondary`、`muted`、`accent`、`destructive`、`border`、`input`、`ring`、`chart-1`..`chart-5`、`sidebar-*`），以及 Windows Phone 语义令牌（`surface`、`inset`、`chrome`、`subtle`、`dim`、`disabled`、`contrast-bg`、`contrast-fg`、`wp-accent`、`wp-accent-dark`、`wp-accent-light`、`on-accent`、`control-border`、`input-bg`、`input-idle`、`input-idle-border`、`input-fg`、`danger`、`warning`、`success`、`info`、`scrim`）。

可通过 `Theme::theme_json(&light_theme, &dark_theme)` 从任意浅/深色 `Theme` 对程序化生成主题 JSON。若在 `nsh.json` 中加载了 `themes/wpui.json` 且未调用 `Theme::apply()`，`nsh-wpui` 会自动读取这些表面令牌。
