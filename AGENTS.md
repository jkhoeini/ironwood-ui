# Ironwood — Agent Instructions

## Project Overview

Ironwood is a Rust-native UI framework with fine-grained reactivity and
swappable platform backends. See README.md for the user-facing overview and
ARCHITECTURE.md for the technical design.

## Repository Structure

```
ironwood/              # Cargo workspace
├── ironwood/          # Main crate (pub API, prelude, re-exports)
├── ironwood-core/     # Reactive: Signal, Memo, Effect, Scope, ListSignal
├── ironwood-runtime/  # App struct, event dispatch, mount, PlatformBackend trait
├── ironwood-layout/   # Taffy integration, Style, measurement cache
├── backends/
│   ├── ironwood-backend-macos/   # Swift/AppKit (not a Cargo crate — Swift package)
│   └── ironwood-backend-mock/    # Pure Rust mock for testing
└── examples/          # Example applications
```

## Build & Test

```bash
just build          # cargo build --workspace
just test           # cargo test --workspace
just lint           # cargo clippy --workspace
just fmt            # cargo fmt --all
just run-example X  # cargo run --example X
```

## Key Conventions

- **No async in the framework.** All reactive propagation is synchronous.
- **No `unsafe` outside of `ironwood-runtime/src/backend.rs`.** The C-ABI
  vtable wrapper is the only place that touches raw pointers.
- **Tests use the mock backend.** Never require AppKit/a window for unit tests.
- **Minimal dependencies.** Only `taffy` and `crossbeam-channel` in the framework.
- **No feature flags** in v0.1. Ship the simple thing first.

## Code Style

- `cargo fmt` with default settings
- `cargo clippy` with no allowed warnings
- No comments unless the WHY is non-obvious
- Public items have rustdoc (one line for simple items, paragraph for complex)
- Error types are enums, not strings

## Architecture Decisions

See DESIGN.md for the 10 design principles. Key rules:

1. Signals are `!Send` — all reactive code runs on the main thread
2. Effects call backend vtable functions directly — no command buffer
3. Components are functions `fn(&Cx) -> ViewNode` — they run exactly once
4. ViewIds are monotonic u64 — never reused within a session
5. Scope drop cascades cleanup of signals, effects, views, and children

## Working on Tasks

- Check PROJECT.org for the current milestone and task assignments
- Each task has a Definition of Done — verify it before marking complete
- Run `just test` before considering any task done
- If a task requires API design decisions, consult TEAM.md personas
