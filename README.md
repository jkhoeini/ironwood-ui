# Ironwood

A Rust-native UI framework with fine-grained reactivity and swappable platform backends.

Rust owns `fn main()`, the process, all state, the UI tree, and layout.
Platform-specific rendering (Swift/AppKit on macOS, GTK on Linux, etc.) is a
swappable backend library implementing a C-ABI vtable.

## Quick Start

```rust
use ironwood_ui::prelude::*;

fn counter(cx: &Cx) -> ViewNode {
    let count = cx.signal(0i32);
    let label = cx.memo(move || format!("{}", count.get()));

    cx.v_stack(vec![
        cx.text("Counter")
            .styled(|s| s.font_size(20.0).font_weight(600)),
        cx.text(label)
            .styled(|s| s.font_size(48.0).font_weight(700)),
        cx.h_stack(vec![
            cx.button("Increment", move || count.update(|n| n + 1)),
            cx.button("Reset", move || count.set(0)),
        ]).styled(|s| s.gap(8.0)),
    ]).styled(|s| s.padding(20.0).gap(16.0))
}
```

To run the app, create a platform backend and call `App::new(backend).mount_and_run`:

```rust
use ironwood_ui::prelude::*;
use ironwood_backend_macos::{MacOSBackend, ffi};

fn main() {
    let vtable = unsafe { ffi::iw_swift_create_backend() };
    let backend = MacOSBackend::new(vtable);
    App::new(backend).mount_and_run(counter);
}
```

For tests, use the mock backend instead:

```rust
use ironwood_ui::prelude::*;
use ironwood_backend_mock::MockBackend;
use std::rc::Rc;

let backend = Rc::new(MockBackend::new());
let app = App::from_rc(backend.clone()).mount(counter);
```

## Features

- **Fine-grained reactivity** — Signals track exactly what changed. O(1) updates, no VDOM diffing.
- **Synchronous propagation** — `signal.set()` fires effects immediately. No async runtime needed.
- **Native views** — Real AppKit/GTK/WinUI widgets, not custom rendering. Platform UX for free.
- **Rust owns everything** — State, UI tree, layout, lifecycle. The backend is a thin rendering library.
- **Taffy layout** — Flexbox in Rust. Deterministic, fast, cross-platform.
- **Testable** — Mock backend records all calls. Test your UI logic without a window.
- **Small** — ~5000 lines of framework code. No JS runtime, no embedded frameworks.

## API Reference

### View Primitives

All view constructors are methods on `Cx`. They return `ViewNode`, which supports `.styled(|s| ...)` for styling.

| Constructor | Signature | Description |
|-------------|-----------|-------------|
| `text` | `cx.text(label)` | Static or reactive text. Accepts `&str`, `String`, `Signal<String>`, or `Memo<String>`. |
| `button` | `cx.button("Label", \|\| { ... })` | Text button with click handler. |
| `icon_button` | `cx.icon_button("sf.symbol", \|\| { ... })` | Button displaying an SF Symbol instead of text. |
| `icon` | `cx.icon("sf.symbol")` | SF Symbol icon (20x20 default). |
| `text_field` | `cx.text_field(signal, "placeholder")` | Single-line text input with two-way binding. |
| `text_area` | `cx.text_area(signal, "placeholder")` | Multi-line text input with two-way binding. |
| `search_field` | `cx.search_field(signal, "placeholder")` | Search input with magnifying glass icon. |
| `image` | `cx.image("path/to/image")` | Image view from file path or named image. |
| `v_stack` | `cx.v_stack(vec![...])` | Vertical stack (column). Default gap: 8px. |
| `h_stack` | `cx.h_stack(vec![...])` | Horizontal stack (row). Default gap: 8px. |
| `scroll` | `cx.scroll(child)` | Scrollable container wrapping a single child. |
| `spacer` | `cx.spacer()` | Flexible space (`flex_grow: 1`). Push siblings apart. |
| `divider` | `cx.divider()` | 1px horizontal line. |

### Interactive Widgets

| Constructor | Signature | Description |
|-------------|-----------|-------------|
| `checkbox` | `cx.checkbox("Label", signal)` | Checkbox bound to `Signal<bool>`. |
| `toggle` | `cx.toggle("Label", signal)` | On/off switch bound to `Signal<bool>`. |
| `slider` | `cx.slider(signal, min, max)` | Horizontal slider bound to `Signal<f64>`. |
| `stepper` | `cx.stepper(signal, min, max, step)` | Increment/decrement control bound to `Signal<f64>`. |
| `dropdown` | `cx.dropdown(&["A", "B"], signal)` | Popup menu bound to `Signal<usize>`. |
| `segmented_control` | `cx.segmented_control(&["A", "B"], signal)` | Segmented button bar bound to `Signal<usize>`. |
| `radio_group` | `cx.radio_group(&["A", "B"], signal)` | Vertical list of radio buttons bound to `Signal<usize>`. |
| `color_picker` | `cx.color_picker(signal)` | Color well bound to `Signal<u32>` (RGBA). |
| `date_picker` | `cx.date_picker(signal, mode)` | Date/time picker bound to `Signal<String>`. |
| `progress` | `cx.progress(value)` | Progress indicator (determinate or indeterminate). |

### Container & Layout Widgets

| Constructor | Signature | Description |
|-------------|-----------|-------------|
| `list` | `cx.list(items, key_fn, builder, on_select)` | Scrollable list with selection tracking. |
| `tab_view` | `cx.tab_view(vec![("Tab", builder)])` | Tabbed container with clickable tab bar. |
| `split_view` | `cx.split_view(left, right)` | Resizable split pane (NSSplitView on macOS). |
| `toolbar` | `cx.toolbar(items)` | Horizontal toolbar bar. |
| `table` | `cx.table(columns, rows, key_fn, builder)` | Table with column headers and data rows. |
| `outline` | `cx.outline(items, builder)` | Recursive tree view with disclosure triangles. |
| `disclosure_group` | `cx.disclosure_group("Label", signal, builder)` | Collapsible section with toggle header. |

### Modifiers & Overlays

| Constructor | Signature | Description |
|-------------|-----------|-------------|
| `with_tooltip` | `cx.with_tooltip(child, "text")` | Adds hover tooltip to any view. |
| `with_badge` | `cx.with_badge(child, count_signal)` | Adds notification badge overlay. |
| `context_menu` | `cx.context_menu(child, &[MenuItem])` | Right-click context menu on any view. |
| `popover` | `cx.popover(anchor, content_builder)` | Popover panel anchored to a view. |
| `alert` | `cx.show_alert(title, msg, buttons, cb)` | Modal alert dialog. |

### Dynamic Views

| Constructor | Signature | Description |
|-------------|-----------|-------------|
| `show` | `cx.show(\|\| condition(), \|cx\| view)` | Conditional rendering. Mounts/unmounts based on a reactive condition. |
| `show_animated` | `cx.show_animated(\|\| cond(), transition, \|cx\| view)` | Conditional rendering with fade/slide/scale transition. |
| `for_each` | `cx.for_each(\|\| items(), \|item\| key, \|cx, item\| view)` | Keyed list rendering with LIS-based minimal diffing. |
| `component` | `cx.component(\|cx\| view)` | Nested scope. Child effects are cleaned up when the parent scope drops. |

### Reactivity

| Primitive | Signature | Description |
|-----------|-----------|-------------|
| `signal` | `cx.signal(initial_value)` | Reactive state. Returns `Signal<T>`. |
| `memo` | `cx.memo(move \|\| computed_value)` | Derived computation. Only re-runs when dependencies change. Returns `Memo<T>`. |
| `effect` | `cx.effect(move \|\| { ... })` | Side effect that re-runs when dependencies change. |
| `batch` | `cx.batch(\|\| { ... })` | Batch multiple signal updates; effects fire once at the end. |
| `interval` | `cx.interval(Duration, move \|\| { ... })` | Repeating timer on a background thread, callback runs on main thread. |

**Signal methods:** `signal.get()`, `signal.set(value)`, `signal.update(|v| v + 1)`, `signal.update_mut(|v| v.push(x))`.

### Application

| Method | Description |
|--------|-------------|
| `cx.set_menu_bar(menus)` | Set the application menu bar with menus and items. |

### Styling

All views support `.styled(|s| ...)` which takes and returns a `Style` builder:

```rust
cx.text("Hello")
    .styled(|s| s.font_size(16.0).font_weight(600).color(Color::hex("#e0e0e0")))
```

**Layout:** `padding(f32)`, `padding_top`, `padding_right`, `padding_bottom`, `padding_left`, `padding_horizontal`, `padding_vertical`, `margin(f32)`, `gap(f32)`, `width(Val)`, `height(Val)`, `min_width(Val)`, `min_height(Val)`, `max_width(Val)`, `max_height(Val)`, `flex_grow(f32)`, `flex_shrink(f32)`, `flex_basis(Val)`, `align_items(Align)`, `justify_content(Justify)`, `align_self(AlignSelf)`

**Typography:** `font_size(f32)`, `font_weight(u16)`, `font_family("monospace")`, `italic()`, `underline()`, `strikethrough()`

**Visual:** `background(Color)`, `color(Color)`, `opacity(f32)`, `border_radius(f32)`, `border_width(f32)`, `border_color(Color)`

### Animation

```rust
cx.show_animated(
    move || visible.get(),
    Transition::Fade,
    |cx| cx.text("Appears with fade"),
)
```

**Transitions:** `Fade`, `SlideLeft`, `SlideRight`, `SlideUp`, `SlideDown`, `Scale`

**Easing:** `Linear`, `EaseIn`, `EaseOut`, `EaseInOut`, `Spring`, `CubicBezier(f64, f64, f64, f64)`

### Enums

| Enum | Variants |
|------|----------|
| `Val` | `Auto`, `Px(f32)`, `Percent(f32)` |
| `Align` | `Stretch` (default), `Start`, `Center`, `End` |
| `Justify` | `Start` (default), `Center`, `End`, `SpaceBetween`, `SpaceAround`, `SpaceEvenly` |
| `AlignSelf` | `Auto` (default), `Start`, `Center`, `End`, `Stretch` |

### Color

```rust
Color::hex("#1a1a2e")        // 6-digit hex
Color::hex("#0000ff80")      // 8-digit hex (with alpha)
Color::rgb(255, 0, 0)        // RGB
Color::rgba(0, 0, 0, 128)    // RGBA
Color::WHITE                 // Named constants: WHITE, BLACK, RED, GREEN, BLUE, TRANSPARENT
```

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
| `counter` | Minimal app: signal, memo, button, `.styled()` |
| `todo` | CRUD list: for_each, text_field, icon_button, scroll, divider, show |
| `showcase` | All components gallery: typography, interactive widgets, layout, animation |
| `timer` | Background thread → main thread updates via interval |
| `calculator` | Grid layout, nested state management |
| `markdown-notes` | Inline markdown parser, live preview, text_area, for_each, component |
| `settings` | macOS-style settings: split_view, tab_view, search_field, badge, slider, toggles |

```bash
# Run an example on macOS
just run-example-macos counter

# Run tests for an example
cargo test -p example-counter
```

## Project Structure

```
ironwood/
├── ironwood-ui/           # Main crate (pub API, re-exports, prelude)
├── ironwood-core/         # Reactive primitives (Signal, Memo, Effect)
├── ironwood-runtime/      # App, Cx, event dispatch, mount, backend trait
├── ironwood-layout/       # Taffy integration, Style, Color, Val, animation
├── backends/
│   ├── ironwood-backend-macos/   # Swift/AppKit implementation
│   └── ironwood-backend-mock/    # Pure Rust, for testing
└── examples/
    ├── counter/
    ├── todo/
    ├── showcase/
    ├── timer/
    ├── calculator/
    ├── markdown-notes/
    └── settings/
```

## Building

```bash
just setup    # Install Rust + tools
just build    # Build framework + mock backend
just test     # Run all tests
just run-example-macos counter   # Run an example on macOS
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
just bench              # Run all benchmarks
just bench-profile signal-propagation   # Profile a specific benchmark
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

## Status

**v0.1.0**

See [PROJECT.org](PROJECT.org) for the full roadmap and task tracking.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
