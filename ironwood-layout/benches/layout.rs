use criterion::{criterion_group, criterion_main, Criterion};

use ironwood_layout::engine::LayoutEngine;
use ironwood_layout::style::Style;
use ironwood_layout::val::Val;

fn noop_measure(_: &str, _: &str, _: f32, _: u16, _: f32) -> (f32, f32) {
    (50.0, 16.0)
}

/// Build a 1000-node tree and compute layout.
/// Structure: 1 root container with 10 section containers, each with 10
/// row containers, each with 10 leaf nodes = 1 + 10 + 100 + 1000 = 1111 nodes.
fn layout_1000_nodes(c: &mut Criterion) {
    c.bench_function("layout_1000_nodes", |b| {
        b.iter(|| {
            let mut engine = LayoutEngine::new();
            let mut next_id: u64 = 1;

            let leaf_style = Style::new()
                .width(Val::Px(80.0))
                .height(Val::Px(24.0));
            let row_style = Style::new()
                .width(Val::Percent(100.0))
                .height(Val::Auto);
            let section_style = Style::new()
                .width(Val::Percent(100.0))
                .height(Val::Auto)
                .gap(4.0);
            let root_style = Style::new()
                .width(Val::Px(1200.0))
                .height(Val::Px(800.0))
                .gap(8.0);

            let mut section_ids = Vec::with_capacity(10);

            for _ in 0..10 {
                let mut row_ids = Vec::with_capacity(10);

                for _ in 0..10 {
                    let mut leaf_ids = Vec::with_capacity(10);

                    for _ in 0..10 {
                        let id = next_id;
                        next_id += 1;
                        engine.add_leaf(id, &leaf_style, None);
                        leaf_ids.push(id);
                    }

                    let row_id = next_id;
                    next_id += 1;
                    engine.add_container(row_id, &row_style, false, &leaf_ids);
                    row_ids.push(row_id);
                }

                let section_id = next_id;
                next_id += 1;
                engine.add_container(section_id, &section_style, true, &row_ids);
                section_ids.push(section_id);
            }

            let root_id = next_id;
            engine.add_container(root_id, &root_style, true, &section_ids);

            engine.compute(root_id, 1200.0, 800.0, &noop_measure);
            let changed = engine.collect_changed_frames(root_id);
            std::hint::black_box(changed);
        });
    });
}

/// Compute layout for an already-built tree (measures pure layout cost
/// without construction overhead).
fn layout_1000_nodes_recompute(c: &mut Criterion) {
    // Build the tree once outside the benchmark loop
    let mut engine = LayoutEngine::new();
    let mut next_id: u64 = 1;

    let leaf_style = Style::new()
        .width(Val::Px(80.0))
        .height(Val::Px(24.0));
    let row_style = Style::new()
        .width(Val::Percent(100.0))
        .height(Val::Auto);
    let section_style = Style::new()
        .width(Val::Percent(100.0))
        .height(Val::Auto)
        .gap(4.0);
    let root_style = Style::new()
        .width(Val::Px(1200.0))
        .height(Val::Px(800.0))
        .gap(8.0);

    let mut section_ids = Vec::with_capacity(10);

    for _ in 0..10 {
        let mut row_ids = Vec::with_capacity(10);
        for _ in 0..10 {
            let mut leaf_ids = Vec::with_capacity(10);
            for _ in 0..10 {
                let id = next_id;
                next_id += 1;
                engine.add_leaf(id, &leaf_style, None);
                leaf_ids.push(id);
            }
            let row_id = next_id;
            next_id += 1;
            engine.add_container(row_id, &row_style, false, &leaf_ids);
            row_ids.push(row_id);
        }
        let section_id = next_id;
        next_id += 1;
        engine.add_container(section_id, &section_style, true, &row_ids);
        section_ids.push(section_id);
    }

    let root_id = next_id;
    engine.add_container(root_id, &root_style, true, &section_ids);

    // Initial compute so prev_frames is populated
    engine.compute(root_id, 1200.0, 800.0, &noop_measure);
    let _ = engine.collect_changed_frames(root_id);

    c.bench_function("layout_1000_nodes_recompute", |b| {
        b.iter(|| {
            engine.compute(root_id, 1200.0, 800.0, &noop_measure);
            let changed = engine.collect_changed_frames(root_id);
            std::hint::black_box(changed);
        });
    });
}

criterion_group!(benches, layout_1000_nodes, layout_1000_nodes_recompute);
criterion_main!(benches);
