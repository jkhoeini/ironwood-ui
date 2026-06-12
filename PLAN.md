# Ironwood UI Framework - Technical Plan

## 1. Overview

Ironwood is a Rust-native UI framework with fine-grained reactivity and swappable platform backends. It targets desktop applications, starting with macOS, with a design that enables future backends (Windows, Linux, web).

### Core Ideas
- **Fine-grained reactivity**: Signal<T>, Memo<T>, Effect with automatic dependency tracking
- **Synchronous propagation**: Two-phase (mark dirty, execute by depth) for glitch-freedom
- **PlatformBackend trait**: ~16 methods that any backend implements
- **Direct calls, no command buffer**: Effects call backend methods directly
- **Taffy layout**: Flexbox in Rust, with measure_text callback
- **Scope-based ownership**: Drop cascades cleanup
- **Build-once components**: Functions run exactly once, wire up signals

## 2. Crate Structure

```
ironwood/                    # Re-exports, prelude
ironwood-core/               # Reactive system (Signal, Memo, Effect, Scope)
ironwood-runtime/            # App, Cx, views, backend trait, event handling
ironwood-layout/             # Taffy integration, Style, measurement cache
backends/ironwood-backend-mock/   # Test backend, records all calls
```

## 3. Reactive System (ironwood-core)

### 3.1 Primitives
- **Signal<T>**: Holds a value. `get()` registers dependency with active observer. `set()` triggers propagation.
- **Memo<T>**: Derived computation. Caches result. Recomputes when sources change. Has depth > sources.
- **Effect**: Side-effect callback. Re-runs when tracked signals change. Used internally to wire signals to backend calls.

### 3.2 Dependency Tracking
Thread-local `TRACKING_STACK: Vec<AnySubscriber>`. When an observer (Memo or Effect) runs, it pushes itself onto the stack. Any `signal.get()` during that execution registers the signal as a source of the active observer.

### 3.3 Propagation Algorithm
Two-phase, synchronous:
1. **Mark phase**: Starting from the changed signal, walk subscribers. Mark memos as dirty. Collect effects.
2. **Execute phase**: Sort collected effects/memos by depth. Execute in order. Memos recompute lazily on first `get()` during this phase.

**Glitch-freedom**: By executing in topological order, no observer sees a stale intermediate. A memo depending on two signals that both change in a batch recomputes once after both are updated.

### 3.4 Cycle Detection
`propagation_depth` counter incremented on each propagation step. Panic with diagnostic message at >100.

### 3.5 Batching
`batch(|| { ... })` sets a flag. Signal sets during batch accumulate dirty marks but don't trigger phase-2. On batch exit, run phase-2 once. Nested batch inherits outer.

### 3.6 Mount-time Deferral
`mounting` flag set during component tree construction. Phase-2 execution deferred until mounting completes. Prevents effects from firing before the view tree is fully built.

## 4. Scope System

Each component creates a `Scope` that owns:
- Signals, Memos, Effects created during the component function
- Child scopes (from nested components, show, for_each)
- Cleanup functions

`Drop for Scope` disposes all owned nodes recursively. Disposed effects skip re-execution. This is the primary memory management mechanism — no manual cleanup needed.

## 5. Platform Backend Trait

```rust
pub trait PlatformBackend {
    fn create_view(&self, id: ViewId, tag: &str);
    fn remove_view(&self, id: ViewId);
    fn set_prop(&self, id: ViewId, key: &str, value: PropValue);
    fn set_frame(&self, id: ViewId, x: f32, y: f32, w: f32, h: f32);
    fn insert_child(&self, parent: ViewId, child: ViewId, index: u32);
    fn remove_child(&self, parent: ViewId, child: ViewId);
    fn move_child(&self, parent: ViewId, child: ViewId, new_index: u32);
    fn set_content_size(&self, id: ViewId, w: f32, h: f32);
    fn measure_text(&self, text: &str, font_family: &str, font_size: f32,
                    font_weight: u16, max_width: f32) -> (f32, f32);
    fn set_event_callback(&self, callback: EventCallback);
    fn make_first_responder(&self, id: ViewId);
    fn set_window_prop(&self, key: &str, value: PropValue);
    fn run_loop(&self);
    fn stop_loop(&self);
    fn wake_main_thread(&self);
    fn destroy(&self);
}
```

### ViewId
Newtype wrapping `u64`. Monotonic allocator via `AtomicU64`. IDs start at 1, 0 is null/root.

### PropValue
```rust
pub enum PropValue {
    F64(f64),
    Bool(bool),
    String(String),
    Color(u32),  // RGBA packed
    Null,
}
```

## 6. View System

### 6.1 View Primitives
- `cx.text(label)` — Static or reactive text label
- `cx.button(label, on_click)` — Button with click handler
- `cx.v_stack(children)` / `cx.h_stack(children)` — Flex column/row containers
- `cx.spacer()` — Flexible space (flex_grow: 1)
- `cx.divider()` — Visual separator
- `cx.scroll(child)` — Scrollable container
- `cx.text_field(signal, placeholder)` — Two-way bound text input

### 6.2 Dynamic Views
- `cx.show(bool_signal, || view)` — Conditional mount/unmount
- `cx.dyn_view(|| view)` — Rebuild subtree on dependency change
- `cx.for_each(list_signal, key_fn, |item| view)` — Keyed list rendering with minimal diffing

### 6.3 Component Model
Components are plain functions: `fn my_component(cx: &Cx) -> ViewNode`. They run exactly once. Dynamic behavior is expressed entirely through signals and effects. Props are passed via closure captures.

```rust
fn counter(cx: &Cx) -> ViewNode {
    let count = cx.signal(0);
    let label = cx.memo(|| format!("Count: {}", count.get()));
    cx.v_stack([
        cx.text(label),
        cx.button("Ping", move || count.update(|n| n + 1)),
    ])
}
```

## 7. Layout Engine (ironwood-layout)

### 7.1 Taffy Integration
The view tree maps 1:1 to a Taffy node tree. After reactive propagation, if any style or text changed, `compute_layout()` runs and `set_frame()` is called for nodes whose geometry changed.

### 7.2 Style API
Builder pattern:
```rust
Style::new()
    .padding(16)
    .gap(8)
    .background(Color::hex("#1a1a2e"))
    .flex_grow(1.0)
```

Maps to both Taffy flex properties and visual props sent to backend.

### 7.3 Text Measurement
`measure_text` callback registered with Taffy. Parameters: text, font_family, font_size, font_weight, max_width. Cache keyed by `(text_hash, font_family, font_size, font_weight, max_width_bucket)` where bucket = `(max_width * 2.0) as u32`.

## 8. Threading Model

All UI work happens on the main thread. Background work uses `std::thread` + `crossbeam::channel`. Pattern:

```rust
let (tx, rx) = crossbeam::unbounded();
std::thread::spawn(move || {
    tx.send(expensive_work()).unwrap();
    backend.wake_main_thread();
});
// On main thread, drain rx in an effect
```

`wake_main_thread()` pokes the platform event loop so it checks the channel.

## 9. Reentrancy Guard

When the framework calls `backend.set_prop()` (e.g., updating a text field's text), the platform may fire change events synchronously. A `suppressing_events` flag prevents re-entrant event processing during prop updates.

## 10. Error Handling

- Cycle detection: panic with diagnostic message
- Unknown prop keys: log warning, no crash
- Backend panics: catch_unwind at FFI boundary (future macOS backend)
- Invalid ViewId: log warning, no crash

## 11. Testing Strategy

- **Unit tests**: Each reactive primitive tested in isolation (ironwood-core)
- **Integration tests**: Full component → mock backend → assertion pipeline
- **Mock backend**: Records all calls as `RecordedCall` enum variants
- **Event simulation**: Mock backend can inject events to test handlers
- **No platform dependency**: All tests run headlessly via mock backend

## 12. Simplicity Budget

Target ~2,500 lines for the framework (excluding tests and examples). This is a hard constraint — complexity beyond this signals the design needs simplification, not more code.
