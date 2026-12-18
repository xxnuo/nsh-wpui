//! Native NSH internationalization (`i18n`) & localization helpers for `nsh-wpui`.
//!
//! Integrates directly with `nsh_core::i18n` (`Translations`, `set_locale`,
//! `available_locales`, `add_translations`) and `nsh_core::element::{locale,
//! locale_settings, layout_rtl}` so all built-in Windows Phone controls and host
//! apps switch languages, regional formatting, and RTL layout reactively.

use std::{collections::HashMap, fmt::Display};

use chrono::Weekday;
use nsh_core::{
    element::{JsError, locale, locale_settings},
    i18n::{Translations, available_locales, set_locale},
    platform::Locale,
    prelude::*,
};

/// Resolves the active BCP-47 [`Locale`] shown by the current NSH surface,
/// falling back safely to `en-US` outside a running reactive runtime.
///
/// Matches NSH's native translation lookup order:
/// `Translations::pick(locale_settings().languages).unwrap_or_else(locale)`.
pub fn active_locale() -> Locale {
    let Some(translations_slot) = try_global::<Translations>() else {
        return Locale::EN_US;
    };
    let translations = translations_slot.get();
    let settings = locale_settings();
    let dev_locale = locale();
    if translations.pick([dev_locale]).is_some()
        || matches!(dev_locale.language(), "zh" | "ar" | "he" | "fa" | "ur")
    {
        return dev_locale;
    }
    translations.pick(settings.languages.iter()).unwrap_or(dev_locale)
}

/// Returns the active BCP-47 locale tag as a [`SharedString`] (e.g. `"en-US"`, `"zh-CN"`).
pub fn active_language() -> SharedString {
    SharedString::from(active_locale().as_str().to_owned())
}

/// Returns `true` when the active surface locale uses Chinese (`zh` / `zh-CN` / `zh-TW` / ...).
pub fn is_chinese() -> bool {
    active_locale().language().eq_ignore_ascii_case("zh")
}

/// Returns `true` when the active surface locale uses Traditional Chinese (`zh-Hant` / `zh-TW` / `zh-HK` / `zh-MO`).
pub fn is_traditional_chinese() -> bool {
    if !is_chinese() {
        return false;
    }
    let tag = active_locale().as_str().to_ascii_lowercase();
    tag.contains("hant") || tag.ends_with("-tw") || tag.ends_with("-hk") || tag.ends_with("-mo")
}

/// Returns `true` when the active surface lays out right-to-left (subscribes to `layout_rtl()`).
pub fn is_rtl() -> bool {
    let rtl_lang = matches!(active_locale().language(), "ar" | "he" | "fa" | "ur");
    if try_global::<Translations>().is_some() {
        nsh_core::element::layout_rtl() || rtl_lang
    } else {
        rtl_lang
    }
}

/// Overrides the active surface locale by BCP-47 tag (`Some("zh-CN")`), or
/// passes `None` to follow the host device settings again.
pub fn set_app_locale(tag: Option<&str>) -> Result<(), String> {
    match tag {
        None => {
            if try_global::<Translations>().is_some() {
                set_locale(None);
            }
            Ok(())
        }
        Some(raw) => {
            let parsed = Locale::parse(raw.trim())
                .ok_or_else(|| format!("invalid BCP-47 locale tag: `{raw}`"))?;
            if try_global::<Translations>().is_some() {
                set_locale(Some(parsed));
            }
            Ok(())
        }
    }
}

/// Looks up a built-in `nsh-wpui` UI string by key (e.g. `"ok"`, `"cancel"`,
/// `"see_more"`), checking host surface `Translations` under `"wpui.<key>"` first
/// so apps can override any library string, then falling back to built-in
/// `zh-Hant` / `zh-CN` / `en` dictionaries.
pub fn wp_text(key: &str) -> SharedString {
    wp_text_args(key, &[])
}

/// Looks up a built-in `nsh-wpui` UI string by key and substitutes `%{name}` placeholders.
pub fn wp_text_args(key: &str, args: &[(&str, &dyn Display)]) -> SharedString {
    let shown = active_locale();
    let namespaced = format!("wpui.{key}");
    if let Some(slot) = try_global::<Translations>() {
        let translations = slot.get();
        if let Some(custom) = translations.lookup(shown.as_str(), &namespaced) {
            return substitute_args(&custom, args);
        }
    }
    let raw = builtin_lookup(shown.as_str(), key).unwrap_or(key);
    substitute_args(raw, args)
}

fn substitute_args(template: &str, args: &[(&str, &dyn Display)]) -> SharedString {
    if args.is_empty() {
        return SharedString::from(template.to_owned());
    }
    let mut out = template.to_owned();
    for (k, v) in args {
        let pat = format!("%{{{k}}}");
        if out.contains(&pat) {
            out = out.replace(&pat, &v.to_string());
        }
    }
    SharedString::from(out)
}

const BUILTIN_KEYS: &[(&str, &str, &str, &str)] = &[
    // (key, en, zh-CN, zh-Hant)
    ("ok", "ok", "确定", "確定"),
    ("cancel", "cancel", "取消", "取消"),
    ("done", "done", "完成", "完成"),
    ("close", "close", "关闭", "關閉"),
    ("back", "back", "返回", "返回"),
    ("clear", "clear", "清除", "清除"),
    ("copy", "copy", "复制", "複製"),
    ("delete", "delete", "删除", "刪除"),
    ("retry", "retry", "重试", "重試"),
    ("search", "search", "搜索", "搜尋"),
    ("loading", "Loading", "正在加载", "載入中"),
    ("see_more", "SEE MORE", "查看更多", "查看更多"),
    ("reorder", "reorder", "排序", "排序"),
    ("today", "Today", "今天", "今天"),
    ("yesterday", "yesterday", "昨天", "昨天"),
    ("just_now", "just now", "刚刚", "剛剛"),
    ("about_minute_ago", "about a minute ago", "约 1 分钟前", "約 1 分鐘前"),
    ("minutes_ago", "%{n} minutes ago", "%{n} 分钟前", "%{n} 分鐘前"),
    ("about_hour_ago", "about an hour ago", "约 1 小时前", "約 1 小時前"),
    ("hours_ago", "%{n} hours ago", "%{n} 小时前", "%{n} 小時前"),
    ("days_ago", "%{n} days ago", "%{n} 天前", "%{n} 天前"),
    ("about_month_ago", "about a month ago", "约 1 个月前", "約 1 個月前"),
    ("months_ago", "%{n} months ago", "%{n} 个月前", "%{n} 個月前"),
    ("over_year_ago", "over a year ago", "1 年多前", "1 年多前"),
    ("only_once", "only once", "仅一次", "僅一次"),
    ("every_day", "every day", "每天", "每天"),
    ("weekdays", "weekdays", "工作日", "工作日"),
    ("weekends", "weekends", "周末", "週末"),
    ("repeats", "repeats", "重复", "重複"),
    ("am", "AM", "上午", "上午"),
    ("pm", "PM", "下午", "下午"),
    ("am_short", "a", "上午", "上午"),
    ("pm_short", "p", "下午", "下午"),
    ("keyboard_lang", "english", "简体中文", "繁體中文"),
    ("enter", "enter", "回车", "輸入"),
    ("call", "call", "呼叫", "撥號"),
    ("enter_pin", "enter PIN", "输入 PIN 码", "輸入 PIN 碼"),
];

fn builtin_lookup(locale_tag: &str, key: &str) -> Option<&'static str> {
    let lower = locale_tag.to_ascii_lowercase();
    let is_zh = lower == "zh" || lower.starts_with("zh-");
    let is_hant = is_zh
        && (lower.contains("hant")
            || lower.ends_with("-tw")
            || lower.ends_with("-hk")
            || lower.ends_with("-mo"));
    BUILTIN_KEYS.iter().find(|&&(k, _, _, _)| k == key).map(|&(_, en, zh_cn, zh_hant)| {
        if is_hant {
            zh_hant
        } else if is_zh {
            zh_cn
        } else {
            en
        }
    })
}

/// Returns the complete built-in `nsh-wpui` translation dictionary keyed by
/// `"en"`, `"zh-CN"`, and `"zh-Hant"` under `"wpui.<key>"`, ready for merging
/// with [`nsh_core::i18n::add_translations`].
pub fn builtin_wpui_translations() -> HashMap<String, HashMap<String, String>> {
    let mut en_map = HashMap::new();
    let mut zh_cn_map = HashMap::new();
    let mut zh_hant_map = HashMap::new();
    for &(key, en, zh_cn, zh_hant) in BUILTIN_KEYS {
        let full_key = format!("wpui.{key}");
        en_map.insert(full_key.clone(), en.to_owned());
        zh_cn_map.insert(full_key.clone(), zh_cn.to_owned());
        zh_hant_map.insert(full_key, zh_hant.to_owned());
    }
    HashMap::from([
        ("en".to_owned(), en_map),
        ("zh-CN".to_owned(), zh_cn_map),
        ("zh-Hant".to_owned(), zh_hant_map),
    ])
}

/// Returns the localized full month name for `month` (`1..=12`).
pub fn format_month_full(month: u32) -> &'static str {
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const ZH: [&str; 12] = [
        "一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月",
        "十一月", "十二月",
    ];
    let idx = (month.clamp(1, 12) - 1) as usize;
    if is_chinese() { ZH[idx] } else { EN[idx] }
}

/// Returns the localized short month name for `month` (`1..=12`).
pub fn format_month_short(month: u32) -> &'static str {
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const ZH: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    let idx = (month.clamp(1, 12) - 1) as usize;
    if is_chinese() { ZH[idx] } else { EN[idx] }
}

/// Returns the localized calendar column header for Sunday-indexed weekday `sun0` (`0..=6`).
pub fn format_weekday_header(sun0: usize) -> &'static str {
    const EN: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];
    const ZH: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
    let idx = sun0 % 7;
    if is_chinese() { ZH[idx] } else { EN[idx] }
}

/// Returns the localized short weekday name (`"Sun"` / `"周日"` / `"週日"`).
pub fn format_weekday_short(wd: Weekday) -> &'static str {
    if is_traditional_chinese() {
        match wd {
            Weekday::Sun => "週日",
            Weekday::Mon => "週一",
            Weekday::Tue => "週二",
            Weekday::Wed => "週三",
            Weekday::Thu => "週四",
            Weekday::Fri => "週五",
            Weekday::Sat => "週六",
        }
    } else if is_chinese() {
        match wd {
            Weekday::Sun => "周日",
            Weekday::Mon => "周一",
            Weekday::Tue => "周二",
            Weekday::Wed => "周三",
            Weekday::Thu => "周四",
            Weekday::Fri => "周五",
            Weekday::Sat => "周六",
        }
    } else {
        match wd {
            Weekday::Sun => "Sun",
            Weekday::Mon => "Mon",
            Weekday::Tue => "Tue",
            Weekday::Wed => "Wed",
            Weekday::Thu => "Thu",
            Weekday::Fri => "Fri",
            Weekday::Sat => "Sat",
        }
    }
}

/// Returns the localized full weekday name for Sunday-indexed day `sun0` (`0..=6`).
pub fn format_weekday_full(sun0: usize) -> &'static str {
    const EN: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    const ZH: [&str; 7] = [
        "星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六",
    ];
    let idx = sun0 % 7;
    if is_chinese() { ZH[idx] } else { EN[idx] }
}

/// Returns the localized AM/PM meridiem string (`compact` controls `"a"`/`"p"` vs `"AM"`/`"PM"` in English).
pub fn format_meridiem(is_pm: bool, compact: bool) -> &'static str {
    if is_chinese() {
        if is_pm { "下午" } else { "上午" }
    } else if compact {
        if is_pm { "p" } else { "a" }
    } else if is_pm {
        "PM"
    } else {
        "AM"
    }
}

/// Formats a floating-point number with locale-appropriate grouping separators and
/// `decimals` fractional digits.
pub fn format_number(value: f64, decimals: usize) -> SharedString {
    let neg = value.is_sign_negative() && value != 0.0;
    let abs = value.abs();
    let formatted = format!("{abs:.decimals$}");
    let (int_part, frac_part) = match formatted.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (formatted.as_str(), None),
    };
    let lang = active_locale().language().to_ascii_lowercase();
    let (group_sep, dec_sep) = match lang.as_str() {
        "de" | "es" | "it" | "nl" | "pt" | "tr" => ('.', ','),
        "fr" => ('\u{202F}', ','),
        _ => (',', '.'),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(group_sep);
        }
        grouped.push(ch);
    }
    let int_grouped: String = grouped.chars().rev().collect();
    let mut out = if neg {
        format!("-{int_grouped}")
    } else {
        int_grouped
    };
    if let Some(frac) = frac_part {
        out.push(dec_sep);
        out.push_str(frac);
    }
    SharedString::from(out)
}

/// Formats a monetary amount using localized symbol conventions (`USD`, `CNY`, `EUR`, `GBP`, `JPY`).
pub fn format_currency(value: f64, currency: &str) -> SharedString {
    let code = currency.trim().to_ascii_uppercase();
    let decimals = if code == "JPY" { 0 } else { 2 };
    let num = format_number(value.abs(), decimals);
    let sign = if value.is_sign_negative() && value != 0.0 {
        "-"
    } else {
        ""
    };
    let sym = match code.as_str() {
        "CNY" | "RMB" => {
            if is_chinese() {
                "¥"
            } else {
                "CN¥"
            }
        }
        "USD" => {
            if is_chinese() {
                "US$"
            } else {
                "$"
            }
        }
        "EUR" => "€",
        "GBP" => "£",
        "JPY" => "¥",
        other => {
            return SharedString::from(format!("{sign}{other} {num}"));
        }
    };
    SharedString::from(format!("{sign}{sym}{num}"))
}

/// Formats a long calendar date localized for the active language
/// (e.g. `"Friday, April 17, 2026"` in English vs `"2026年4月17日 星期五"` in Chinese).
pub fn format_date_long(year: i32, month: u32, day: u32, wd: Weekday) -> SharedString {
    let sun0 = wd.num_days_from_sunday() as usize;
    if is_chinese() {
        format!("{year}年{month}月{day}日 {}", format_weekday_full(sun0)).into()
    } else {
        format!(
            "{}, {} {}, {}",
            format_weekday_full(sun0),
            format_month_full(month),
            day,
            year
        )
        .into()
    }
}

/// Formats a clock time (`hour24`, `minute`) localized for the active language and 12h/24h preference.
pub fn format_time_localized(hour24: u32, minute: u32, use_12h: bool) -> SharedString {
    let h = hour24 % 24;
    let m = minute % 60;
    if !use_12h {
        return format!("{h:02}:{m:02}").into();
    }
    let is_pm = h >= 12;
    let h12 = match h % 12 {
        0 => 12,
        v => v,
    };
    let mer = format_meridiem(is_pm, false);
    if is_chinese() {
        format!("{mer} {h12}:{m:02}").into()
    } else {
        format!("{h12}:{m:02} {mer}").into()
    }
}

/// Snapshot of the surface's active locale state exposed by [`WpI18n`] to TSX.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct LocaleInfo {
    /// Active resolved BCP-47 locale tag (e.g. `"en-US"`, `"zh-CN"`).
    pub locale: String,
    /// Primary language subtag (e.g. `"en"`, `"zh"`).
    pub language: String,
    /// `true` when the active surface lays out right-to-left.
    pub is_rtl: bool,
    /// Sorted list of available translation locale tags loaded on this surface.
    pub available: Vec<String>,
}

/// Runtime NSH internationalization module exported to TSX (`WpI18n`).
#[module]
pub struct WpI18n;

#[module]
impl WpI18n {
    /// Returns the active resolved [`LocaleInfo`] snapshot for this surface.
    pub fn current() -> LocaleInfo {
        let loc = active_locale();
        LocaleInfo {
            locale: loc.as_str().to_owned(),
            language: loc.language().to_owned(),
            is_rtl: is_rtl(),
            available: available_locales(),
        }
    }

    /// Sets the surface locale to the given BCP-47 tag (e.g. `"zh-CN"` or `"en-US"`).
    pub fn set(locale: String) -> Result<(), JsError> {
        set_app_locale(Some(&locale)).map_err(JsError::Type)
    }

    /// Clears any manual locale override so the surface follows host device settings again.
    pub fn follow_system() {
        let _ = set_app_locale(None);
    }

    /// Returns the sorted list of locale tags registered on this surface.
    pub fn available() -> Vec<String> {
        available_locales()
    }

    /// Returns `true` when the current layout direction is right-to-left.
    pub fn is_rtl() -> bool {
        is_rtl()
    }

    /// Looks up a localized built-in `nsh-wpui` string key (e.g. `"ok"`, `"see_more"`).
    pub fn text(key: String) -> String {
        wp_text(&key).to_string()
    }
}

/// Registers [`WpI18n`] in the `nsh-wpui` native module registry.
#[allow(dead_code)]
pub(crate) fn register(registry: &mut Registry) {
    registry.module::<WpI18n>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[test]
    fn non_runtime_defaults_are_english_and_never_panic() {
        assert_eq!(active_locale(), Locale::EN_US);
        assert!(!is_chinese());
        assert!(!is_rtl());
        assert_eq!(wp_text("ok"), "ok");
        assert_eq!(wp_text("cancel"), "cancel");
        assert_eq!(wp_text("see_more"), "SEE MORE");
        assert_eq!(format_month_full(4), "April");
        assert_eq!(format_number(12345.67, 2), "12,345.67");
        assert_eq!(format_currency(99.5, "USD"), "$99.50");
        assert!(set_app_locale(Some("zh-CN")).is_ok());
        assert!(set_app_locale(Some("invalid locale tag!")).is_err());
    }

    #[component]
    fn I18nHarness() -> impl IntoElement {
        crate::init();
        view()
            .w_full()
            .h_full()
            .flex_col()
            .gap(px(crate::tokens::SPACE_2))
            .child(
                view()
                    .flex_row()
                    .gap(px(crate::tokens::SPACE_2))
                    .child(crate::button("zh").on_press(|| {
                        let _ = set_app_locale(Some("zh-CN"));
                    }))
                    .child(crate::button("override").on_press(|| {
                        nsh_core::i18n::add_translations(HashMap::from([(
                            "zh-CN".to_owned(),
                            HashMap::from([("wpui.see_more".to_owned(), "全部内容".to_owned())]),
                        )]));
                    }))
                    .child(crate::button("rtl").on_press(|| {
                        let _ = set_app_locale(Some("ar"));
                    })),
            )
            .child(crate::body(move || wp_text("see_more")))
            .child(crate::caption(move || {
                crate::ui::toolkit_ext::format_wp_relative_time(12)
            }))
            .child(crate::caption(move || {
                crate::ui::toolkit_ext::summarize_days_of_week(&[
                    "Monday".into(),
                    "Wednesday".into(),
                ])
            }))
            .child(crate::caption(move || {
                if is_rtl() { "rtl:yes" } else { "rtl:no" }
            }))
            .child(
                crate::hub_section()
                    .header("Featured")
                    .is_header_interactive(true),
            )
            .child(crate::relative_time_text().seconds_ago(12))
    }

    #[test]
    fn headless_set_locale_updates_built_in_components_and_host_overrides() {
        let translations = Translations::from_json(
            r#"{
                "en": {"hello": "Hello"},
                "zh-CN": {"hello": "你好"}
            }"#,
        )
        .unwrap();
        let config = EngineConfig {
            viewport: Viewport::new(px(400.0), px(600.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(
                nsh_testing::windowed_root::<I18nHarness>().translations(translations),
            )
        };
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        app.wait_for("text:SEE MORE").unwrap();
        app.wait_for("text:just now").unwrap();
        app.wait_for("text:Mon, Wed").unwrap();
        app.wait_for("text:rtl:no").unwrap();

        app.press("role:button[zh]").unwrap();
        app.wait_for("text:查看更多").unwrap();
        app.wait_for("text:刚刚").unwrap();
        app.wait_for("text:周一、周三").unwrap();

        // Host app can override any `wpui.<key>` string via add_translations.
        app.press("role:button[override]").unwrap();
        app.wait_for("text:全部内容").unwrap();

        // Switching to Arabic flips RTL layout direction.
        app.press("role:button[rtl]").unwrap();
        app.wait_for("text:rtl:yes").unwrap();
    }
}
