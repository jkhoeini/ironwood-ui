# Ironwood Design Principles

## 1. Rust Owns Everything

Rust is the binary entry point, the process owner, and the orchestrator.
The platform backend is a library that Rust calls — never the reverse.
All state lives in Rust signals. The backend has no domain state.

## 2. Fine-Grained Reactivity

No virtual DOM. No tree diffing. Signals track exactly what changed.
Effects update exactly what needs updating. O(1) per signal change,
not O(tree size).

Components run once to wire up the reactive graph. After that, only
signal subscriptions drive updates. This matches how native views work —
they are stateful objects that want in-place mutation, not recreation.

## 3. Synchronous by Default

Signal propagation is synchronous and immediate. When you call
`signal.set(value)`, all dependent memos recompute and all effects fire
before `set()` returns. No async executor, no polling, no wakers.

The frame tick is the event callback. Events arrive → Rust processes
synchronously → returns to platform event loop. Zero wasted frames.

## 4. Platform Backend as a Library

The PlatformBackend is a C-ABI vtable — a struct of function pointers.
Any language that can produce C-callable functions can implement a backend:
Swift, C++, Rust (mock), etc.

Backends are swappable. Same Ironwood code, different native renderers.
A mock backend enables headless testing of the entire reactive pipeline.

## 5. Simplicity Budget

Every feature has a complexity cost. Before adding anything, ask:
- Does the framework need this, or does the app?
- Can the user build this from existing primitives?
- Does this pull its weight for the 80% case?

Ironwood ships ~2500 lines of framework code. That is the budget.
Features that would double the codebase must prove exceptional value.

## 6. Correct by Construction

- ViewIds are monotonic (never reused) — no aliasing bugs
- Scopes own their children — drop cascades cleanup
- Effects run in topological order — no glitches
- Circular dependencies panic with diagnostics — no silent loops
- Mount-time effects are deferred — no calls to nonexistent views

## 7. Zero Serialization in Hot Path

Effects call backend vtable functions directly. One function-pointer call
per property change. No command buffer, no JSON, no FlatBuffers, no arena.
The only serialization is JSON payloads in infrequent events (text_change).

## 8. Layout is Data

Taffy computes layout as a pure function from styles to geometry.
The backend just positions views at the exact frames Rust computes.
Layout is deterministic, fast, and cross-platform.

## 9. Testable Without a Platform

The mock backend records all vtable calls into a Vec<RecordedCall>.
Tests can assert: "after setting this signal, these backend calls happened
in this order." No AppKit, no window, no GPU.

## 10. Documentation is a Feature

Every public type has a rustdoc comment. Every concept has a tutorial.
Example apps demonstrate real patterns, not toy snippets. The README
gets you to a running app in under 5 minutes.
