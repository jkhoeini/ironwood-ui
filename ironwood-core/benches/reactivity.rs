use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

use ironwood_core::memo::Memo;
use ironwood_core::runtime::Runtime;
use ironwood_core::signal::Signal;

/// Create 1 signal and N memos that each depend on it, then update the signal.
/// Measures fan-out propagation cost.
fn signal_propagation_fan_out(c: &mut Criterion) {
    let mut group = c.benchmark_group("signal_propagation_fan_out");
    for n in [10, 100, 1000] {
        group.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, &n| {
            b.iter(|| {
                Runtime::reset();
                let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
                let mut memos = Vec::with_capacity(n);
                for _ in 0..n {
                    let m = Memo::<i32>::new(Runtime::with(|rt| {
                        rt.create_memo(move || sig.get() + 1)
                    }));
                    memos.push(m);
                }
                // Update the source signal -- all N memos become dirty
                sig.set(42);
                // Force evaluation of all memos
                for m in &memos {
                    let _ = m.get();
                }
            });
        });
    }
    group.finish();
}

/// Chain of N memos: m0 = sig+1, m1 = m0+1, ..., m(N-1) = m(N-2)+1.
/// Update the source signal and read the tail.
fn memo_chain_depth(c: &mut Criterion) {
    let mut group = c.benchmark_group("memo_chain_depth");
    for n in [10, 50, 80] {
        group.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, &n| {
            b.iter(|| {
                Runtime::reset();
                let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));

                // First memo reads the signal
                let mut prev = Memo::<i32>::new(Runtime::with(|rt| {
                    rt.create_memo(move || sig.get() + 1)
                }));

                // Chain the rest: each reads the previous memo
                for _ in 1..n {
                    let p = prev;
                    prev = Memo::<i32>::new(Runtime::with(|rt| {
                        rt.create_memo(move || p.get() + 1)
                    }));
                }

                // Update source and read the tail
                sig.set(1);
                let _ = prev.get();
            });
        });
    }
    group.finish();
}

/// Batch-update 100 signals that all feed a single effect, measuring
/// how batching coalesces notifications.
fn batch_100_signals(c: &mut Criterion) {
    c.bench_function("batch_100_signals", |b| {
        b.iter_custom(|iters| {
            let mut total = std::time::Duration::ZERO;
            for _ in 0..iters {
                Runtime::reset();
                let mut signals = Vec::with_capacity(100);
                for i in 0..100 {
                    let sid = Runtime::with(|rt| rt.create_signal(i as i32));
                    signals.push(Signal::<i32>::new(sid));
                }
                let sigs = signals.clone();
                Runtime::with(|rt| {
                    rt.create_effect(move || {
                        let mut sum = 0i32;
                        for s in &sigs {
                            sum = sum.wrapping_add(s.get());
                        }
                        std::hint::black_box(sum);
                    });
                });

                let sigs2 = signals.clone();
                let start = std::time::Instant::now();
                Runtime::with(|rt| {
                    rt.batch(|| {
                        for (i, s) in sigs2.iter().enumerate() {
                            s.set((i * 2) as i32);
                        }
                    });
                });
                total += start.elapsed();
            }
            total
        });
    });
}

criterion_group!(benches, signal_propagation_fan_out, memo_chain_depth, batch_100_signals);
criterion_main!(benches);
