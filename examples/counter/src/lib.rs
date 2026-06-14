use ironwood_ui::prelude::*;

pub fn counter(cx: &Cx) -> ViewNode {
    let count = cx.signal(0i32);
    let label = cx.memo(move || format!("{}", count.get()));

    cx.v_stack(vec![
        cx.text("Counter")
            .styled(|s| s.font_size(20.0).font_weight(600).opacity(0.5)),
        cx.text(label)
            .styled(|s| s.font_size(48.0).font_weight(700)),
        cx.h_stack(vec![
            cx.button("Increment", move || count.update(|n| n + 1))
                .styled(|s| s.flex_grow(1.0)),
            cx.button("Reset", move || count.set(0))
                .styled(|s| s.flex_grow(1.0)),
        ]).styled(|s| s.gap(8.0)),
    ]).styled(|s| s.padding(20.0).padding_top(48.0).gap(16.0))
}
