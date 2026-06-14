use std::rc::Rc;
use ironwood_ui::prelude::*;

pub fn showcase(cx: &Cx) -> ViewNode {
    cx.set_menu_bar(vec![
        ("File", vec![
            ("New", Rc::new(|| {})),
            ("Open", Rc::new(|| {})),
        ]),
        ("Help", vec![
            ("About", Rc::new(|| {})),
        ]),
    ]);

    cx.on_key("cmd+n", || {});

    cx.scroll(cx.v_stack(vec![
        cx.text("Component Showcase")
            .styled(|s| s.font_size(24.0).font_weight(700)),
        cx.text("Every Ironwood widget in one place")
            .styled(|s| s.font_size(13.0).opacity(0.5)),
        section_typography(cx),
        cx.divider(),
        section_icons(cx),
        cx.divider(),
        section_buttons(cx),
        cx.divider(),
        section_stacks(cx),
        cx.divider(),
        section_inputs(cx),
        cx.divider(),
        section_controls(cx),
        cx.divider(),
        section_selection(cx),
        cx.divider(),
        section_advanced_selection(cx),
        cx.divider(),
        section_media(cx),
        cx.divider(),
        section_dynamic(cx),
        cx.divider(),
        section_list(cx),
        cx.divider(),
        section_tabs(cx),
        cx.divider(),
        section_containers(cx),
        cx.divider(),
        section_overlays(cx),
        cx.divider(),
        section_pickers(cx),
        cx.divider(),
        section_animation(cx),
        cx.divider(),
        section_toolbar(cx),
        cx.divider(),
        section_spacer(cx),
    ]).styled(|s| s.padding(24.0).padding_top(48.0).gap(20.0)))
}

fn section_header(cx: &Cx, title: &str) -> ViewNode {
    cx.text(title)
        .styled(|s| s.font_size(13.0).font_weight(600).opacity(0.6))
}

fn section_typography(cx: &Cx) -> ViewNode {
    cx.v_stack(vec![
        section_header(cx, "Typography"),
        cx.text("Small text").styled(|s| s.font_size(12.0)),
        cx.text("Body text").styled(|s| s.font_size(14.0)),
        cx.text("Large text").styled(|s| s.font_size(16.0)),
        cx.text("Heading 3").styled(|s| s.font_size(20.0).font_weight(600)),
        cx.text("Heading 2").styled(|s| s.font_size(24.0).font_weight(700)),
        cx.text("Heading 1").styled(|s| s.font_size(32.0).font_weight(700)),
        cx.text("Bold text").styled(|s| s.font_weight(700)),
        cx.text("Light text").styled(|s| s.font_weight(300)),
        cx.text("Italic text").styled(|s| s.italic()),
        cx.text("Bold italic").styled(|s| s.font_weight(700).italic()),
        cx.text("Underlined text").styled(|s| s.underline()),
        cx.text("Strikethrough text").styled(|s| s.strikethrough()),
        cx.text("Fixed-width text").styled(|s| s.font_family("monospace")),
        cx.text("Code snippet").styled(|s| s.font_family("monospace").font_size(13.0)),
    ]).styled(|s| s.gap(6.0))
}

fn section_icons(cx: &Cx) -> ViewNode {
    cx.v_stack(vec![
        section_header(cx, "Icons"),
        cx.text("cx.icon (SF Symbols):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.h_stack(vec![
            cx.icon("star.fill"),
            cx.icon("folder"),
            cx.icon("gear"),
            cx.icon("bell.fill"),
            cx.icon("heart.fill"),
        ]).styled(|s| s.gap(12.0)),
        cx.text("cx.icon_button:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.h_stack(vec![
            cx.with_tooltip(cx.icon_button("plus.circle", || {}), "Add item"),
            cx.with_tooltip(cx.icon_button("trash", || {}), "Delete"),
            cx.with_tooltip(cx.icon_button("square.and.arrow.up", || {}), "Share"),
        ]).styled(|s| s.gap(8.0)),
    ]).styled(|s| s.gap(8.0))
}

fn section_buttons(cx: &Cx) -> ViewNode {
    let click_count = cx.signal(0i32);
    let label = cx.memo(move || format!("Clicked {} times", click_count.get()));

    cx.v_stack(vec![
        section_header(cx, "Buttons"),
        cx.h_stack(vec![
            cx.button("Action A", || {}),
            cx.button("Action B", || {}),
            cx.button("Action C", || {}),
        ]).styled(|s| s.gap(8.0)),
        cx.button("Click me!", move || click_count.update(|n| n + 1)),
        cx.text(label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.text("With tooltip:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.with_tooltip(cx.button("Hover me", || {}), "This is a tooltip"),
    ]).styled(|s| s.gap(10.0))
}

fn section_stacks(cx: &Cx) -> ViewNode {
    cx.v_stack(vec![
        section_header(cx, "Stack Layouts"),
        cx.text("Horizontal:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.h_stack(vec![
            cx.text("Left"),
            cx.text("Center"),
            cx.text("Right"),
        ]).styled(|s| s.gap(16.0)),
        cx.text("Nested:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.h_stack(vec![
            cx.v_stack(vec![cx.text("Col 1 Row 1"), cx.text("Col 1 Row 2")]).styled(|s| s.gap(4.0)),
            cx.v_stack(vec![cx.text("Col 2 Row 1"), cx.text("Col 2 Row 2")]).styled(|s| s.gap(4.0)),
        ]).styled(|s| s.gap(24.0)),
    ]).styled(|s| s.gap(10.0))
}

fn section_inputs(cx: &Cx) -> ViewNode {
    let input = cx.signal(String::new());
    let mirror = cx.memo(move || {
        let t = input.get();
        if t.is_empty() {
            "Type something above...".to_string()
        } else {
            format!("You typed: {t}")
        }
    });

    let search = cx.signal(String::new());
    let search_label = cx.memo(move || {
        let q = search.get();
        if q.is_empty() {
            "Search for something...".to_string()
        } else {
            format!("Searching: {q}")
        }
    });

    let notes = cx.signal(String::new());

    cx.v_stack(vec![
        section_header(cx, "Inputs"),
        cx.text("Text field:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.text_field(input, "Type here..."),
        cx.text(mirror).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.text("Text area:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.text_area(notes, "Write longer text here...").styled(|s| s.height(Val::Px(60.0))),
        cx.text("Search field:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.search_field(search, "Search..."),
        cx.text(search_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_controls(cx: &Cx) -> ViewNode {
    let notifications = cx.signal(true);
    let dark_mode = cx.signal(false);

    let notif_label = cx.memo(move || {
        if notifications.get() {
            "Notifications: ON".to_string()
        } else {
            "Notifications: OFF".to_string()
        }
    });

    let dark_label = cx.memo(move || {
        if dark_mode.get() {
            "Dark mode: ON".to_string()
        } else {
            "Dark mode: OFF".to_string()
        }
    });

    let stepper_val = cx.signal(5.0);
    let stepper_label = cx.memo(move || format!("Quantity: {:.0}", stepper_val.get()));

    cx.v_stack(vec![
        section_header(cx, "Controls"),
        cx.checkbox("Enable notifications", notifications),
        cx.text(notif_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.toggle("Dark mode", dark_mode),
        cx.text(dark_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.text("Stepper (1-20, step 1):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.stepper(stepper_val, 1.0, 20.0, 1.0),
        cx.text(stepper_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_selection(cx: &Cx) -> ViewNode {
    let size_options = &["Small", "Medium", "Large"];
    let selected_index = cx.signal(0usize);
    let slider_value = cx.signal(50.0);

    let size_label = cx.memo(move || {
        let options = ["Small", "Medium", "Large"];
        let idx = selected_index.get();
        format!("Selected: {} (index {})", options[idx], idx)
    });

    let slider_label = cx.memo(move || {
        format!("Value: {:.0}", slider_value.get())
    });

    cx.v_stack(vec![
        section_header(cx, "Selection"),
        cx.text("Dropdown:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.dropdown(size_options, selected_index),
        cx.text(size_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.text("Slider:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.slider(slider_value, 0.0, 100.0),
        cx.text(slider_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_advanced_selection(cx: &Cx) -> ViewNode {
    let seg_options = &["Day", "Week", "Month", "Year"];
    let seg_index = cx.signal(0usize);
    let seg_label = cx.memo(move || {
        let options = ["Day", "Week", "Month", "Year"];
        format!("View: {}", options[seg_index.get()])
    });

    let radio_options = &["Draft", "Review", "Published"];
    let radio_index = cx.signal(0usize);
    let radio_label = cx.memo(move || {
        let options = ["Draft", "Review", "Published"];
        format!("Status: {}", options[radio_index.get()])
    });

    cx.v_stack(vec![
        section_header(cx, "Segmented & Radio"),
        cx.text("Segmented control:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.segmented_control(seg_options, seg_index),
        cx.text(seg_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.text("Radio group:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.radio_group(radio_options, radio_index),
        cx.text(radio_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_media(cx: &Cx) -> ViewNode {
    let badge_count = cx.signal(3u32);
    let badge_label = cx.memo(move || format!("Badge count: {}", badge_count.get()));

    cx.v_stack(vec![
        section_header(cx, "Media & Badges"),
        cx.text("Image (SF Symbols via cx.image):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.h_stack(vec![
            cx.image("star.fill"),
            cx.image("photo"),
        ]).styled(|s| s.gap(12.0)),
        cx.text("Determinate progress (70%):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.progress(0.7),
        cx.text("Indeterminate progress:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.progress(ProgressValue::Indeterminate),
        cx.text("Badge on icon:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.h_stack(vec![
            cx.with_badge(cx.icon("bell.fill"), badge_count),
            cx.button("+1", move || badge_count.update(|n| n + 1)),
            cx.button("Clear", move || badge_count.set(0)),
        ]).styled(|s| s.gap(12.0)),
        cx.text(badge_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_dynamic(cx: &Cx) -> ViewNode {
    let items = cx.signal(vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()]);
    let count = cx.memo(move || format!("{} items", items.get().len()));
    let show_extra = cx.signal(false);

    cx.v_stack(vec![
        section_header(cx, "Dynamic Content"),
        cx.text("for_each:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.for_each(
            move || items.get(),
            |item| item.clone(),
            |cx, item| cx.text(item.as_str()),
        ),
        cx.text(count).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.h_stack(vec![
            cx.button("Add", move || {
                let mut v = items.get();
                v.push(format!("Item {}", v.len() + 1));
                items.set(v);
            }),
            cx.button("Remove", move || {
                let mut v = items.get();
                v.pop();
                items.set(v);
            }),
        ]).styled(|s| s.gap(8.0)),
        cx.text("show (conditional):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.button("Toggle Extra", move || show_extra.set(!show_extra.get())),
        cx.show(move || show_extra.get(), |cx| {
            cx.text("Conditionally visible content").styled(|s| s.padding(8.0))
        }),
        cx.text("component (child scope):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.component(|cx| {
            let inner = cx.signal(0i32);
            let label = cx.memo(move || format!("Inner scope count: {}", inner.get()));
            cx.h_stack(vec![
                cx.button("+1", move || inner.update(|n| n + 1)),
                cx.text(label),
            ]).styled(|s| s.gap(8.0))
        }),
    ]).styled(|s| s.gap(8.0))
}

fn section_list(cx: &Cx) -> ViewNode {
    let selected_item = cx.signal(String::from("None"));

    let selected_label = cx.memo(move || {
        format!("Selected: {}", selected_item.get())
    });

    let items = vec![
        "Inbox".to_string(),
        "Drafts".to_string(),
        "Sent".to_string(),
        "Archive".to_string(),
    ];

    let sel = selected_item;
    cx.v_stack(vec![
        section_header(cx, "List"),
        cx.list(
            move || items.clone(),
            |item| item.clone(),
            |cx, item| cx.text(item.as_str()),
            move |key: String| sel.set(key),
        ).styled(|s| s.height(Val::Px(140.0))),
        cx.text(selected_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_tabs(cx: &Cx) -> ViewNode {
    cx.v_stack(vec![
        section_header(cx, "Tab View"),
        cx.tab_view(vec![
            ("General", Box::new(|cx: &Cx| {
                cx.v_stack(vec![
                    cx.text("General settings"),
                    cx.text("Configure basic options here.").styled(|s| s.font_size(12.0).opacity(0.6)),
                ]).styled(|s| s.gap(4.0).padding(8.0))
            })),
            ("Advanced", Box::new(|cx: &Cx| {
                cx.v_stack(vec![
                    cx.text("Advanced settings"),
                    cx.text("Power-user options live here.").styled(|s| s.font_size(12.0).opacity(0.6)),
                ]).styled(|s| s.gap(4.0).padding(8.0))
            })),
            ("About", Box::new(|cx: &Cx| {
                cx.text("Ironwood Component Showcase v1.0").styled(|s| s.padding(8.0))
            })),
        ]).styled(|s| s.height(Val::Px(160.0))),
    ]).styled(|s| s.gap(8.0))
}

fn section_containers(cx: &Cx) -> ViewNode {
    let expanded = cx.signal(false);

    cx.v_stack(vec![
        section_header(cx, "Containers"),
        cx.text("Disclosure group:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.disclosure_group("More details", expanded, |cx| {
            cx.v_stack(vec![
                cx.text("Hidden content revealed!"),
                cx.text("This appears when expanded.").styled(|s| s.font_size(12.0).opacity(0.6)),
            ]).styled(|s| s.gap(4.0).padding(8.0))
        }),
        cx.text("Split view:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.split_view(
            cx.v_stack(vec![
                cx.text("Left Pane").styled(|s| s.font_weight(600)),
                cx.text("Sidebar content").styled(|s| s.font_size(12.0).opacity(0.6)),
                cx.text("More sidebar items here.").styled(|s| s.font_size(12.0).opacity(0.6)),
            ]).styled(|s| s.gap(4.0).padding(8.0)),
            cx.v_stack(vec![
                cx.text("Right Pane").styled(|s| s.font_weight(600)),
                cx.text("Main content area").styled(|s| s.font_size(12.0).opacity(0.6)),
                cx.text("This pane fills the remaining space.").styled(|s| s.font_size(12.0).opacity(0.6)),
            ]).styled(|s| s.gap(4.0).padding(8.0)),
        ).styled(|s| s.height(Val::Px(140.0))),
    ]).styled(|s| s.gap(8.0))
}

fn section_overlays(cx: &Cx) -> ViewNode {
    let popover_visible = cx.signal(false);

    cx.v_stack(vec![
        section_header(cx, "Overlays"),
        cx.text("Popover:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.popover(
            cx.button("Show Popover", move || popover_visible.set(!popover_visible.get())),
            popover_visible,
            |cx| {
                cx.v_stack(vec![
                    cx.text("Popover Content").styled(|s| s.font_weight(600)),
                    cx.text("Floating panel with extra info.").styled(|s| s.font_size(12.0)),
                ]).styled(|s| s.gap(4.0).padding(12.0))
            },
        ),
    ]).styled(|s| s.gap(8.0))
}

fn section_pickers(cx: &Cx) -> ViewNode {
    let color = cx.signal(0xFF3366FFu32);
    let color_label = cx.memo(move || format!("Color: #{:08X}", color.get()));

    let date = cx.signal(String::from("2026-06-14"));
    let date_label = cx.memo(move || format!("Date: {}", date.get()));

    cx.v_stack(vec![
        section_header(cx, "Pickers"),
        cx.text("Color picker:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.color_picker(color),
        cx.text(color_label).styled(|s| s.font_size(12.0).opacity(0.6)),
        cx.text("Date picker:").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.date_picker(date, ironwood_ui::DatePickerMode::Date),
        cx.text(date_label).styled(|s| s.font_size(12.0).opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}

fn section_animation(cx: &Cx) -> ViewNode {
    let visible = cx.signal(true);

    cx.v_stack(vec![
        section_header(cx, "Animation"),
        cx.text("show_animated (fade transition):").styled(|s| s.font_size(12.0).opacity(0.5)),
        cx.button("Toggle", move || visible.set(!visible.get())),
        cx.show_animated(
            move || visible.get(),
            Transition::Fade,
            |cx| {
                cx.text("Fading content")
                    .styled(|s| s.font_size(16.0).font_weight(600).padding(12.0))
            },
        ),
    ]).styled(|s| s.gap(8.0))
}

fn section_toolbar(cx: &Cx) -> ViewNode {
    cx.v_stack(vec![
        section_header(cx, "Toolbar"),
        cx.toolbar(vec![
            cx.icon_button("plus", || {}),
            cx.icon_button("folder", || {}),
            cx.spacer(),
            cx.icon_button("gear", || {}),
        ]),
    ]).styled(|s| s.gap(8.0))
}

fn section_spacer(cx: &Cx) -> ViewNode {
    cx.v_stack(vec![
        section_header(cx, "Spacer & Divider"),
        cx.h_stack(vec![
            cx.text("Left"),
            cx.spacer(),
            cx.text("Right"),
        ]),
        cx.divider(),
        cx.text("Content below divider").styled(|s| s.opacity(0.6)),
    ]).styled(|s| s.gap(8.0))
}
