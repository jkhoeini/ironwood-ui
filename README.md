# Ironwood

A Rust-native UI framework with fine-grained reactivity and swappable platform backends.

Rust owns `fn main()`, the process, all state, the UI tree, and layout.
Platform-specific rendering (Swift/AppKit on macOS, GTK on Linux, etc.) is a
swappable backend library implementing a C-ABI vtable.

## Quick Start

```rust
use ironwood::prelude::*;

fn main() {
    ironwood::run(counter);
}

fn counter(cx: &Cx) -> ViewNode {
    let count = cx.signal(0);
    let label = cx.memo(|| format!("Count: {}", count.get()));

    cx.v_stack([
        cx.text(label),
        cx.button("Increment", move || count.update(|n| n + 1)),
        cx.button("Reset", move || count.set(0)),
    ])
}
```

## Features

- **Fine-grained reactivity** — Signals track exactly what changed. O(1) updates, no VDOM diffing.
- **Synchronous propagation** — `signal.set()` fires effects immediately. No async runtime needed.
- **Native views** — Real AppKit/GTK/WinUI widgets, not custom rendering. Platform UX for free.
- **Rust owns everything** — State, UI tree, layout, lifecycle. The backend is a thin rendering library.
- **Taffy layout** — Flexbox in Rust. Deterministic, fast, cross-platform.
- **Testable** — Mock backend records all calls. Test your UI logic without a window.
- **Small** — ~2500 lines of framework code. No JS runtime, no embedded frameworks.

## Architecture

```
Your App (Rust)
  → Ironwood Framework (reactive core + layout + view system)
    → PlatformBackend (C-ABI vtable)
      → macOS: Swift/AppKit
      → Linux: C++/GTK (future)
      → Test:  Mock backend (pure Rust)
```

## Examples

| Example | What it demonstrates |
|---------|---------------------|
| `counter` | Minimal app: signal, memo, effect, button |
| `todo` | CRUD list: ListSignal, for_each, text input |
| `showcase` | All components gallery with all props |
| `timer` | Background thread → main thread updates |
| `calculator` | Grid layout, nested state management |
| `markdown-notes` | Inline markdown parser, live preview, for_each |

```bash
# Run an example
just run-example counter
```

## Project Structure

```
ironwood/
├── ironwood/              # Main crate (pub API, re-exports)
├── ironwood-core/         # Reactive primitives (Signal, Memo, Effect)
├── ironwood-runtime/      # App, event dispatch, mount, backend trait
├── ironwood-layout/       # Taffy integration, measurement cache
├── backends/
│   ├── ironwood-backend-macos/   # Swift/AppKit implementation
│   └── ironwood-backend-mock/    # Pure Rust, for testing
└── examples/
    ├── counter/
    ├── todo/
    ├── showcase/
    ├── timer/
    └── calculator/
```

## Building

```bash
just setup    # Install Rust + tools
just build    # Build framework + mock backend
just test     # Run all tests
just run-example counter   # Run an example with mock backend
```

## Performance

Ironwood is designed so performance falls out of correct architecture, not manual optimization.

### Design Principles

- **O(affected) propagation** — `signal.set()` only touches subscribers of that signal, not all signals. Dirty marking walks the subscriber graph; execution is topologically sorted by depth.
- **Allocation-free hot paths** — After initial mount, signal updates and effect re-runs reuse existing allocations. Source tracking uses pre-allocated vectors swapped in/out.
- **Incremental layout** — Taffy recomputes only subtrees with dirty styles. Text measurement is cached by (text, font, size, weight, max_width) with font-aware cache keys.
- **Minimal FFI round-trips** — Layout diffing (`collect_changed_frames`) only calls `set_frame` for views whose geometry actually changed. `for_each` batches child operations.
- **LIS-based list diffing** — `for_each` uses longest-increasing-subsequence to compute minimal Insert/Remove/Move operations, avoiding unnecessary view recreation.

### Frame Budget

At 60fps you have 16ms per frame. At 120fps, 8ms. Ironwood targets the following budget:

| Phase | Budget | What happens |
|-------|--------|-------------|
| Signal propagation | <1ms | Dirty marking + effect scheduling |
| Effect execution | <2ms | Re-run affected effects (typically <10) |
| Layout computation | <4ms | Taffy flexbox for dirty subtrees |
| Backend calls | <4ms | `set_frame`, `set_prop` across FFI |
| **Total** | **<11ms** | Leaves headroom for platform rendering |

### Measuring Performance

```bash
# Run benchmarks (requires criterion)
just bench

# Profile a specific benchmark
just bench-profile signal-propagation

# Run with DHAT memory profiler
just run-dhat counter
```

### Key Benchmarks

| Benchmark | What it measures | Target |
|-----------|-----------------|--------|
| `signal_propagation_fan_out` | 1 signal → N effects | <100ns per effect |
| `memo_chain_depth` | N-deep memo chain recompute | O(N) linear |
| `batch_100_signals` | 100 signal updates in batch, flush | <50μs total |
| `layout_1000_nodes` | Taffy compute for 1000-node tree | <2ms |
| `diff_1000_items` | LIS diff of 1000-element list | <500μs |
| `for_each_reorder_100` | Reconcile 100-item list reorder | <1ms |
| `ffi_round_trip` | Single backend vtable call overhead | <100ns |

### Profiling Tips

- **CPU**: Use `cargo instruments -t time` on macOS or `perf` on Linux
- **Allocations**: Use DHAT (`cargo run --features dhat-heap`) to find hot allocation sites
- **Flamegraph**: `cargo flamegraph --example counter` for end-to-end profiles
- **Layout**: Enable `IRONWOOD_LAYOUT_TRACE=1` to log layout computation times

## Status

**v0.1 — In Development**

See [PROJECT.org](PROJECT.org) for the full roadmap and task tracking.

## License

MIT OR Apache-2.0
