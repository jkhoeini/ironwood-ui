use ironwood::prelude::*;

pub fn showcase(cx: &Cx) -> ViewNode {
    cx.scroll(cx.v_stack(vec![
        cx.text("Component Showcase")
            .styled(|s| s.font_size(24.0).font_weight(700)),
        section_typography(cx),
        cx.divider(),
        section_buttons(cx),
        cx.divider(),
        section_stacks(cx),
        cx.divider(),
        section_inputs(cx),
        cx.divider(),
        section_spacer(cx),
    ]).styled(|s| s.padding(24.0).padding_top(48.0).gap(20.0)))
}

fn section_header(cx: &Cx, title: &str) -> ViewNode {
    cx.text(title)
        .styled(|s| s.font_size(16.0).font_weight(600).opacity(0.7))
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
    ]).styled(|s| s.gap(6.0))
}

fn section_buttons(cx: &Cx) -> ViewNode {
    let click_count = cx.signal(0i32);
    let label = cx.memo(move || format!("Clicked {} times", click_count.get()));

    cx.v_stack(vec![
        section_header(cx, "Buttons"),
        cx.h_stack(vec![
            cx.button("Default", || {}),
            cx.button("Primary", || {}),
            cx.button("Danger", || {}),
        ]).styled(|s| s.gap(8.0)),
        cx.button("Click me!", move || click_count.update(|n| n + 1)),
        cx.text(label).styled(|s| s.font_size(12.0).opacity(0.6)),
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

    cx.v_stack(vec![
        section_header(cx, "Inputs"),
        cx.text_field(input, "Type here..."),
        cx.text(mirror).styled(|s| s.font_size(12.0).opacity(0.6)),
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
