# Ironwood Architecture

## Overview

Ironwood is a Rust-native UI framework with fine-grained reactivity and
swappable platform backends. Rust owns the process, state, UI tree, and layout.
Platform-specific rendering (Swift/AppKit, GTK, WinUI) is a library implementing
a C-ABI vtable.

## Layers

```
┌─────────────────────────────────────────────────┐
│  Application Layer                               │
│  User's component functions, signals, app logic  │
│  uses: ironwood (pub API)                        │
└───────────────────────┬─────────────────────────┘
                        │
┌───────────────────────▼─────────────────────────┐
│  Ironwood Framework (platform-agnostic)          │
│                                                  │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────┐ │
│  │ Reactive │ │ View     │ │ Layout (Taffy)   │ │
│  │ Core     │ │ System   │ │ + measure cache  │ │
│  │          │ │          │ │                  │ │
│  │ Signal   │ │ ViewNode │ │ Style → Geometry │ │
│  │ Memo     │ │ Scope    │ │ MeasureFunc CB   │ │
│  │ Effect   │ │ show     │ │                  │ │
│  │ Batch    │ │ for_each │ │                  │ │
│  └──────────┘ └──────────┘ └──────────────────┘ │
│                                                  │
│  ┌──────────────────────────────────────────────┐│
│  │ Runtime: App, event dispatch, mount, batch   ││
│  └──────────────────────────────────────────────┘│
│                                                  │
│  ┌──────────────────────────────────────────────┐│
│  │ PlatformBackend trait (Rust-safe C vtable)   ││
│  └──────────────────────┬───────────────────────┘│
└─────────────────────────┼────────────────────────┘
                          │
┌─────────────────────────▼────────────────────────┐
│  Backend Implementations (swappable)              │
│                                                   │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────┐  │
│  │ macOS    │ │ Mock     │ │ (future: GTK,    │  │
│  │ AppKit   │ │ Testing  │ │  WinUI, terminal)│  │
│  └──────────┘ └──────────┘ └──────────────────┘  │
└───────────────────────────────────────────────────┘
```

## Key Design Decisions

1. **Fine-grained reactivity** — Signals, not VDOM diffing
2. **Synchronous propagation** — No async executor, no futures
3. **Build-once components** — Functions run once, effects update
4. **Direct vtable calls** — No command buffer in hot path
5. **Taffy layout** — Flexbox in Rust, cross-platform
6. **C-ABI boundary** — Any language can implement a backend
7. **Scope-based ownership** — Drop cascades cleanup

## Crate Structure

```
ironwood/              # Cargo workspace root
├── ironwood/          # Main crate (pub API, re-exports, prelude)
├── ironwood-core/     # Reactive primitives (Signal, Memo, Effect)
├── ironwood-runtime/  # App, Cx, event dispatch, mount, backend trait
├── ironwood-layout/   # Taffy integration, Style, Color, Val, measurement cache
├── backends/
│   ├── ironwood-backend-macos/   # Swift/AppKit
│   └── ironwood-backend-mock/    # Pure Rust, for testing
└── examples/
    ├── counter/         # Minimal: signal, memo, button
    ├── todo/            # CRUD list: for_each, icon_button, scroll
    ├── showcase/        # All components gallery (typography, inputs, stacks)
    ├── timer/           # Background thread → main thread via interval
    ├── calculator/      # Nested state, grid layout
    └── markdown-notes/  # Markdown parser, live preview, text_area
```

## Data Flow

```
User Event (click, type, resize)
  → Platform backend fires EventCallbackFn
  → Runtime dispatches to registered handler
  → Handler calls signal.set(new_value)
  → Phase 1: mark all transitive dependents dirty
  → Phase 2: execute in topological order (by depth)
    → Memos recompute
    → Effects fire:
      → backend.set_prop() for property changes
      → mark layout dirty if style/text changed
  → If layout dirty: Taffy recomputes
    → backend.measure_text() for cache misses
    → backend.set_frame() for changed nodes
  → Callback returns → platform resumes event loop
```

## Threading Model

- **Main thread**: All reactive code, all vtable calls, all layout
- **Background threads**: Network, file I/O, timers
- **Bridge**: crossbeam channel + backend.wake_main_thread()
- **Rule**: Signals are not Send. Background → main via message channel.
