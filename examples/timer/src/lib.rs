use std::time::{Duration, Instant};

use ironwood::prelude::*;

pub fn timer(cx: &Cx) -> ViewNode {
    let elapsed_ms = cx.signal(0u64);
    let running = cx.signal(false);
    let start_time = cx.signal(None::<Instant>);
    let offset_ms = cx.signal(0u64);

    let display = cx.memo(move || {
        let ms = elapsed_ms.get();
        let secs = ms as f64 / 1000.0;
        format!("{secs:.1}s")
    });

    cx.interval(Duration::from_millis(50), move || {
        if running.get() {
            if let Some(t0) = start_time.get() {
                elapsed_ms.set(offset_ms.get() + t0.elapsed().as_millis() as u64);
            }
        }
    });

    let start = move || {
        start_time.set(Some(Instant::now()));
        offset_ms.set(elapsed_ms.get());
        running.set(true);
    };
    let stop = move || {
        if running.get() {
            if let Some(t0) = start_time.get() {
                elapsed_ms.set(offset_ms.get() + t0.elapsed().as_millis() as u64);
            }
            running.set(false);
        }
    };
    let reset = move || {
        running.set(false);
        elapsed_ms.set(0);
        offset_ms.set(0);
        start_time.set(None);
    };

    cx.v_stack(vec![
        cx.text("Timer")
            .styled(|s| s.font_size(20.0).font_weight(600).opacity(0.5)),
        cx.text(display)
            .styled(|s| s.font_size(64.0).font_weight(200)),
        cx.h_stack(vec![
            cx.button("Start", start).styled(|s| s.flex_grow(1.0)),
            cx.button("Stop", stop).styled(|s| s.flex_grow(1.0)),
            cx.button("Reset", reset).styled(|s| s.flex_grow(1.0)),
        ]).styled(|s| s.gap(8.0)),
    ]).styled(|s| s.padding(20.0).padding_top(48.0).gap(16.0))
}
