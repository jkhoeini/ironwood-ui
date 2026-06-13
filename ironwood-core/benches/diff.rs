use criterion::{criterion_group, criterion_main, Criterion};

use ironwood_core::list::diff;

/// Diff two 1000-element lists where every item survives but order changes.
/// old = [0, 1, 2, ..., 999], new = [999, 998, ..., 0] (full reverse).
fn diff_1000_items_reverse(c: &mut Criterion) {
    let old: Vec<u64> = (0..1000).collect();
    let new: Vec<u64> = (0..1000).rev().collect();

    c.bench_function("diff_1000_items_reverse", |b| {
        b.iter(|| {
            let ops = diff(&old, &new);
            std::hint::black_box(ops);
        });
    });
}

/// Diff two 1000-element lists that are identical (best case -- no ops).
fn diff_1000_items_identical(c: &mut Criterion) {
    let old: Vec<u64> = (0..1000).collect();
    let new: Vec<u64> = (0..1000).collect();

    c.bench_function("diff_1000_items_identical", |b| {
        b.iter(|| {
            let ops = diff(&old, &new);
            std::hint::black_box(ops);
        });
    });
}

/// Simulate for_each reorder: take 100 items [0..100], shuffle to a
/// deterministic permutation (rotate by 37 positions).
fn diff_reorder_100(c: &mut Criterion) {
    let old: Vec<u64> = (0..100).collect();
    // Rotate left by 37: items 37..100 then 0..37
    let mut new: Vec<u64> = (37..100).collect();
    new.extend(0..37);

    c.bench_function("diff_reorder_100", |b| {
        b.iter(|| {
            let ops = diff(&old, &new);
            std::hint::black_box(ops);
        });
    });
}

/// Diff where half the items are removed and half are new (worst-case churn).
fn diff_1000_items_half_replaced(c: &mut Criterion) {
    let old: Vec<u64> = (0..1000).collect();
    // Keep evens, replace odds with new IDs starting at 1000
    let new: Vec<u64> = (0..1000)
        .map(|i| if i % 2 == 0 { i } else { i + 1000 })
        .collect();

    c.bench_function("diff_1000_items_half_replaced", |b| {
        b.iter(|| {
            let ops = diff(&old, &new);
            std::hint::black_box(ops);
        });
    });
}

criterion_group!(
    benches,
    diff_1000_items_reverse,
    diff_1000_items_identical,
    diff_reorder_100,
    diff_1000_items_half_replaced
);
criterion_main!(benches);
