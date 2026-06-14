use ironwood_ui::prelude::*;
use std::rc::Rc;

pub fn settings_app(cx: &Cx) -> ViewNode {
    cx.set_menu_bar(vec![
        ("File", vec![
            ("New Window", Rc::new(|| {})),
            ("Close", Rc::new(|| {})),
        ]),
        ("Edit", vec![
            ("Undo", Rc::new(|| {})),
            ("Redo", Rc::new(|| {})),
        ]),
    ]);

    let sidebar_items = vec![
        "General".to_string(),
        "Appearance".to_string(),
        "Notifications".to_string(),
        "Privacy".to_string(),
        "Advanced".to_string(),
    ];

    let active_section = cx.signal(String::from("General"));

    let sel = active_section;
    let sidebar = cx.v_stack(vec![
        cx.text("Settings").styled(|s| s.font_size(18.0).font_weight(700).padding_bottom(12.0)),
        cx.search_field(cx.signal(String::new()), "Search settings..."),
        cx.list(
            move || sidebar_items.clone(),
            |item| item.clone(),
            |cx, item| cx.text(item.as_str()),
            move |key: String| sel.set(key),
        ).styled(|s| s.flex_grow(1.0)),
    ]).styled(|s| s.gap(8.0).padding(16.0).padding_top(38.0).min_width(Val::Px(150.0)).width(Val::Px(200.0)));

    let content = cx.tab_view(vec![
        ("General", Box::new(general_tab as fn(&Cx) -> ViewNode)),
        ("Appearance", Box::new(appearance_tab as fn(&Cx) -> ViewNode)),
        ("Notifications", Box::new(notifications_tab as fn(&Cx) -> ViewNode)),
    ]).styled(|s| s.padding_top(8.0));

    cx.split_view(sidebar, content)
}

fn general_tab(cx: &Cx) -> ViewNode {
    let username = cx.signal(String::from("user@example.com"));
    let auto_save = cx.signal(true);
    let save_interval = cx.signal(5.0);
    let save_label = cx.memo(move || format!("Auto-save every {:.0} minutes", save_interval.get()));

    cx.v_stack(vec![
        cx.text("General").styled(|s| s.font_size(18.0).font_weight(700)),
        cx.divider(),
        cx.text("Account").styled(|s| s.font_weight(600)),
        cx.text_field(username, "Email address"),
        cx.divider(),
        cx.text("Saving").styled(|s| s.font_weight(600)),
        cx.toggle("Auto-save", auto_save),
        cx.show_animated(
            move || auto_save.get(),
            Transition::Fade,
            move |cx| {
                cx.v_stack(vec![
                    cx.slider(save_interval, 1.0, 30.0),
                    cx.text(save_label).styled(|s| s.font_size(12.0).opacity(0.6)),
                ]).styled(|s| s.gap(4.0))
            },
        ),
        cx.divider(),
        cx.disclosure_group("Advanced Options", cx.signal(false), |cx| {
            cx.v_stack(vec![
                cx.checkbox("Enable debug logging", cx.signal(false)),
                cx.checkbox("Send crash reports", cx.signal(true)),
                cx.checkbox("Beta features", cx.signal(false)),
            ]).styled(|s| s.gap(6.0).padding(8.0))
        }),
    ]).styled(|s| s.gap(10.0).padding(20.0))
}

fn appearance_tab(cx: &Cx) -> ViewNode {
    let theme_options = &["Light", "Dark", "System"];
    let theme = cx.signal(2usize);
    let theme_label = cx.memo(move || {
        let options = ["Light", "Dark", "System"];
        format!("Theme: {}", options[theme.get()])
    });

    let font_size = cx.signal(1usize);
    let accent_color = cx.signal(0xFF0066FFu32);
    let accent_label = cx.memo(move || format!("Accent: #{:06X}", accent_color.get() >> 8));

    cx.v_stack(vec![
        cx.text("Appearance").styled(|s| s.font_size(18.0).font_weight(700)),
        cx.divider(),
        cx.text("Theme").styled(|s| s.font_weight(600)),
        cx.segmented_control(theme_options, theme),
        cx.text(theme_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.divider(),
        cx.text("Font Size").styled(|s| s.font_weight(600)),
        cx.radio_group(&["Small", "Medium", "Large"], font_size),
        cx.divider(),
        cx.text("Accent Color").styled(|s| s.font_weight(600)),
        cx.h_stack(vec![
            cx.color_picker(accent_color),
            cx.text(accent_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        ]).styled(|s| s.gap(12.0).align_items(Align::Center)),
    ]).styled(|s| s.gap(10.0).padding(20.0))
}

fn notifications_tab(cx: &Cx) -> ViewNode {
    let push = cx.signal(true);
    let email = cx.signal(false);
    let sound = cx.signal(true);
    let badge_count = cx.signal(5u32);
    let quiet_start = cx.signal(22.0);
    let quiet_label = cx.memo(move || {
        let h = quiet_start.get() as u32;
        format!("Quiet hours start: {:02}:00", h)
    });

    cx.v_stack(vec![
        cx.text("Notifications").styled(|s| s.font_size(18.0).font_weight(700)),
        cx.divider(),
        cx.text("Channels").styled(|s| s.font_weight(600)),
        cx.toggle("Push notifications", push),
        cx.toggle("Email notifications", email),
        cx.toggle("Sound alerts", sound),
        cx.divider(),
        cx.text("Quiet Hours").styled(|s| s.font_weight(600)),
        cx.slider(quiet_start, 0.0, 23.0),
        cx.text(quiet_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.divider(),
        cx.text("Preview").styled(|s| s.font_weight(600)),
        cx.h_stack(vec![
            cx.with_badge(
                cx.with_tooltip(
                    cx.icon("bell.fill").styled(|s| s.width(Val::Px(24.0)).height(Val::Px(24.0))),
                    "Unread notifications",
                ),
                badge_count,
            ),
            {
                let bc = badge_count;
                let badge_f64 = cx.signal(bc.get() as f64);
                let bf = badge_f64;
                cx.effect(move || {
                    bc.set(bf.get() as u32);
                });
                cx.stepper(badge_f64, 0.0, 99.0, 1.0)
            },
        ]).styled(|s| s.gap(12.0).align_items(Align::Center)),
    ]).styled(|s| s.gap(10.0).padding(20.0))
}
