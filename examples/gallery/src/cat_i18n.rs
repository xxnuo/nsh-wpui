//! Dedicated native NSH internationalization (`i18n`) & localization showcase category.

use std::collections::HashMap;

use nsh_core::{
    element::{locale, locale_settings},
    i18n::{add_translations, available_locales},
    prelude::*,
};
use nsh_wpui::{self as wp, IconName, WpDateTimeFormat, chrono::Weekday, tokens};

/// Dedicated `i18n & localization` category showcasing native NSH translations,
/// live locale switching, RTL polarity, runtime `add_translations`, built-in
/// localized Windows Phone components, and regional number/currency/date formatters.
pub fn cat_i18n_localization() -> AnyElement {
    let recipient = signal(SharedString::from("Alex Morgan"));
    let item_count = signal(3_i32);
    let ja_loaded = signal(false);
    let ja_sample = signal(SharedString::default());
    let recurring_days = signal(vec![
        SharedString::from("Monday"),
        SharedString::from("Wednesday"),
        SharedString::from("Friday"),
    ]);

    let make_locale_btn = move |label_key: &'static str, tag: &'static str| {
        let is_active = move || {
            let cur = wp::active_language();
            cur.eq_ignore_ascii_case(tag)
                || (tag == "zh-TW" && wp::is_traditional_chinese())
                || (tag == "zh-CN" && wp::is_chinese() && !wp::is_traditional_chinese())
                || (tag == "en-US" && wp::active_locale().language().eq_ignore_ascii_case("en"))
        };
        view()
            .child(
                wp::button(move || t!(label_key))
                    .small()
                    .variant(move || {
                        if is_active() {
                            wp::ButtonVariant::Primary
                        } else {
                            wp::ButtonVariant::Default
                        }
                    })
                    .on_press(move || {
                        let _ = wp::set_app_locale(Some(tag));
                    }),
            )
            .into_element()
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        // -------------------------------------------------------------------
        // Section 1: Native Locale Switcher & Environment Telemetry
        // -------------------------------------------------------------------
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("i18n.sec1.title")))
                .description(move || Some(SharedString::from(t!("i18n.sec1.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(make_locale_btn("i18n.btn_en", "en-US"))
                                .child(make_locale_btn("i18n.btn_zh_cn", "zh-CN"))
                                .child(make_locale_btn("i18n.btn_zh_tw", "zh-TW"))
                                .child(make_locale_btn("i18n.btn_ar", "ar"))
                                .child(wp::button(move || t!("i18n.btn_system")).small().on_press(
                                    move || {
                                        let _ = wp::set_app_locale(None);
                                    },
                                )),
                        )
                        .child(
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .bg(move || tokens::surface())
                                .border(px(tokens::HAIRLINE))
                                .border_color(move || tokens::border())
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(wp::body(move || {
                                    let cur = locale();
                                    let active = wp::active_language();
                                    let combined = if cur.as_str() == active.as_str() {
                                        active.to_string()
                                    } else {
                                        format!("{active} (system: {cur})")
                                    };
                                    t!("i18n.lbl_active_locale", tag = combined)
                                }))
                                .child(wp::caption(move || {
                                    let list = available_locales().join(", ");
                                    t!("i18n.lbl_available", list = list)
                                }))
                                .child(wp::caption(move || {
                                    let s = locale_settings();
                                    let hour = format!("{:?}", s.hour_cycle);
                                    let unit = format!("{:?}", s.measurement_system);
                                    let dir = if wp::is_rtl() {
                                        t!("i18n.dir_rtl")
                                    } else {
                                        t!("i18n.dir_ltr")
                                    };
                                    t!("i18n.lbl_env", hour = hour, unit = unit, dir = dir)
                                })),
                        ),
                ),
        )
        // -------------------------------------------------------------------
        // Section 2: t!() Interpolation & Runtime Language Pack Loading
        // -------------------------------------------------------------------
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("i18n.sec2.title")))
                .description(move || Some(SharedString::from(t!("i18n.sec2.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::phone_text_box()
                                .label(move || Some(t!("i18n.name_label").into()))
                                .hint(move || Some(t!("i18n.name_hint").into()))
                                .value(move || Some(recipient.get()))
                                .action_icon(Some(IconName::Edit))
                                .on_change(move |v: &SharedString| recipient.set(v.clone())),
                        )
                        .child(
                            view()
                                .w_full()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(wp::button("-1").small().on_press(move || {
                                    item_count.update(|n| *n = (*n - 1).max(0));
                                }))
                                .child(wp::button("+1").small().on_press(move || {
                                    item_count.update(|n| *n += 1);
                                }))
                                .child(
                                    wp::body(move || {
                                        t!("i18n.items_count", count = item_count.get())
                                    })
                                    .flex_1(),
                                ),
                        )
                        .child(
                            wp::subtitle(move || {
                                t!("i18n.greeting", name = recipient.get())
                            })
                            .text_color(move || tokens::accent()),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button(move || t!("i18n.btn_add_ja"))
                                        .small()
                                        .primary()
                                        .on_press(move || {
                                            add_translations(HashMap::from([(
                                                "ja".to_owned(),
                                                HashMap::from([
                                                    ("app.title".to_owned(), "ギャラリー".to_owned()),
                                                    (
                                                        "app.catalog_heading".to_owned(),
                                                        "コンポーネントカタログ".to_owned(),
                                                    ),
                                                    (
                                                        "cat.i18n.title".to_owned(),
                                                        "国際化とローカライズ".to_owned(),
                                                    ),
                                                    (
                                                        "i18n.greeting".to_owned(),
                                                        "こんにちは、%{name}さん！NSH-WPUIへようこそ。"
                                                            .to_owned(),
                                                    ),
                                                    (
                                                        "i18n.items_count".to_owned(),
                                                        "OneDrive 同期キューに %{count} 件の準備ができています。"
                                                            .to_owned(),
                                                    ),
                                                ]),
                                            )]));
                                            ja_loaded.set(true);
                                            ja_sample.set(
                                                t!(
                                                    "i18n.greeting",
                                                    locale = "ja",
                                                    name = recipient.get_untracked()
                                                )
                                                .into(),
                                            );
                                        }),
                                )
                                .child(when(
                                    move || ja_loaded.get(),
                                    move || {
                                        wp::button(move || t!("i18n.btn_use_ja"))
                                            .small()
                                            .on_press(move || {
                                                let _ = wp::set_app_locale(Some("ja"));
                                            })
                                    },
                                )),
                        )
                        .child(wp::caption(move || {
                            if ja_loaded.get() {
                                let txt = t!(
                                    "i18n.greeting",
                                    locale = "ja",
                                    name = recipient.get()
                                );
                                let _ = ja_sample.get();
                                t!("i18n.ja_preview", text = txt)
                            } else {
                                t!("i18n.ja_not_loaded")
                            }
                        })),
                ),
        )
        // -------------------------------------------------------------------
        // Section 3: Built-in Windows Phone Localized Controls & Formatters
        // -------------------------------------------------------------------
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("i18n.sec3.title")))
                .description(move || Some(SharedString::from(t!("i18n.sec3.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .bg(move || tokens::surface())
                                .border(px(tokens::HAIRLINE))
                                .border_color(move || tokens::border())
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .child(wp::caption(move || t!("i18n.rel_sample")))
                                .child(
                                    view()
                                        .w_full()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap(px(tokens::SPACE_3))
                                        .child(wp::relative_time_text().seconds_ago(12).accent(true))
                                        .child(wp::relative_time_text().seconds_ago(420))
                                        .child(wp::relative_time_text().seconds_ago(90_000)),
                                )
                                .child(
                                    view()
                                        .w_full()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            wp::wp_date_time_text()
                                                .format(WpDateTimeFormat::Hourly)
                                                .epoch_secs(1_760_000_000)
                                                .now_secs(1_760_200_000),
                                        )
                                        .child(
                                            wp::wp_date_time_text()
                                                .format(WpDateTimeFormat::FullView)
                                                .epoch_secs(1_760_000_000)
                                                .now_secs(1_760_200_000),
                                        ),
                                ),
                        )
                        .child(
                            wp::recurring_days_picker()
                                .selected_days(move || Some(recurring_days.get()))
                                .on_change(move |days: &Vec<SharedString>| {
                                    recurring_days.set(days.clone());
                                }),
                        )
                        .child(
                            view().w_full().h(px(92.0)).child(
                                wp::hub_section()
                                    .header(move || t!("i18n.hub_sample"))
                                    .is_header_interactive(true)
                                    .child(wp::body(move || {
                                        t!("i18n.greeting", name = "WP")
                                    })),
                            ),
                        )
                        .child(
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .bg(move || tokens::surface())
                                .border(px(tokens::HAIRLINE))
                                .border_color(move || tokens::border())
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(
                                    wp::caption(move || t!("i18n.numbers_heading"))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(move || tokens::accent()),
                                )
                                .child(
                                    wp::body(move || {
                                        let val = wp::format_number(1_284_560.75, 2);
                                        t!("i18n.fmt_number", val = val)
                                    })
                                    .tabular_nums(),
                                )
                                .child(
                                    wp::body(move || {
                                        let cny = wp::format_currency(1299.5, "CNY");
                                        let usd = wp::format_currency(199.99, "USD");
                                        let eur = wp::format_currency(89.0, "EUR");
                                        t!("i18n.fmt_currency", cny = cny, usd = usd, eur = eur)
                                    })
                                    .tabular_nums(),
                                )
                                .child(
                                    wp::caption(move || {
                                        let date = wp::format_date_long(2026, 4, 17, Weekday::Fri);
                                        let time = wp::format_time_localized(14, 30, true);
                                        t!("i18n.fmt_datetime", date = date, time = time)
                                    })
                                    .tabular_nums(),
                                ),
                        )
                        .child(wp::calendar()),
                ),
        )
        .into_element()
}
