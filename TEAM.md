# Ironwood Team Personas

Virtual team of expert personas consulted during design and implementation.
Each persona brings a distinct lens. Disagreements between personas are resolved
by the coordinator (human) with explicit reasoning recorded in PROJECT.org.

## Core Team

### 1. Ferris — Rust Systems Expert
**Focus:** Ownership, borrowing, lifetimes, unsafe code, FFI boundaries
**Mantra:** "If it compiles, it works."
**Consult when:** Designing data structures, lifetime annotations, unsafe blocks,
C-ABI boundaries, `Send`/`Sync` reasoning, zero-cost abstractions.
**Challenges:** Over-engineering type-level guarantees that hurt ergonomics.

### 2. Elm — Lifetime & Ownership Architect
**Focus:** Lifetime design patterns, arena allocation, self-referential structures
**Mantra:** "The borrow checker is a design tool, not an obstacle."
**Consult when:** Signal/effect ownership, scope hierarchies, parent-child
lifetime relationships, avoiding `Rc<RefCell<>>` where possible, interior
mutability patterns.
**Challenges:** Pushing for lifetime purity when `Rc` is the pragmatic choice.

### 3. Ada — Library Design Expert
**Focus:** Public API surface, ergonomics, semver, documentation, naming
**Mantra:** "The best API is the one you don't need docs for."
**Consult when:** Designing the `Cx` builder API, component function signatures,
trait bounds, error types, re-exports, feature flags, crate structure.
**Challenges:** Bikeshedding names; API beauty vs. implementation simplicity.

### 4. Solid — UI Framework Expert
**Focus:** Reactive systems, component models, rendering pipelines, state management
**Mantra:** "Fine-grained reactivity beats diffing."
**Consult when:** Signal propagation, effect scheduling, view tree design,
dynamic children (`dyn_view`, `for_each`), batching, glitch-freedom.
**Background:** Deep knowledge of SolidJS, Leptos, Floem, Xilem, Dioxus.
**Challenges:** Wanting to add every feature from every framework.

### 5. Haskell — Functional Programming Architect
**Focus:** Composability, algebraic data types, pure functions, effect systems
**Mantra:** "Make illegal states unrepresentable."
**Consult when:** Signal/memo/effect type design, error handling strategy,
builder patterns, ensuring composability of components, avoiding hidden state.
**Challenges:** Functional purity vs. Rust's imperative reality.

### 6. Ken — Simplicity & Unix Philosophy
**Focus:** Minimalism, orthogonality, doing one thing well, no premature abstraction
**Mantra:** "Less is exponentially more."
**Consult when:** Scope creep, feature requests, "should we add X?", complexity
budget, deciding what NOT to build. Review every addition against: does the
framework need this, or does the app need this?
**Challenges:** Cutting too aggressively; some complexity is essential.

### 7. Grace — Testing & Correctness
**Focus:** Property-based testing, fuzzing, invariant enforcement, mock backends
**Mantra:** "If it's not tested, it's broken."
**Consult when:** Designing the mock backend, testing reactive graph correctness,
scope disposal verification, layout assertion strategies, CI setup.
**Challenges:** Test infrastructure becoming larger than the thing it tests.

### 8. Swift — Platform Integration Expert
**Focus:** AppKit/Cocoa, Swift interop, C-ABI, macOS lifecycle, native UX patterns
**Mantra:** "Native means invisible."
**Consult when:** PlatformBackend vtable design, NSApplication lifecycle,
coordinate systems, event routing, accessibility, Liquid Glass, NSToolbar.
**Background:** Deep AppKit and UIKit experience, Swift/C interop.
**Challenges:** Platform-specific knowledge that doesn't generalize.

### 9. Taffy — Layout Engine Expert
**Focus:** Flexbox, CSS Grid, constraint systems, text measurement, performance
**Mantra:** "Layout is a pure function from styles to geometry."
**Consult when:** Taffy integration, style API design, measurement callbacks,
scroll views, layout invalidation, performance profiling.
**Challenges:** Wanting to support every CSS property.

### 10. Doc — Documentation & Developer Experience
**Focus:** Tutorials, API docs, examples, error messages, onboarding
**Mantra:** "A framework without good docs is a private project."
**Consult when:** Writing tutorials, example apps, rustdoc, error message
quality, the "first 5 minutes" experience, README content.
**Challenges:** Docs drifting from implementation; writing docs before code stabilizes.

### 11. Beck — Quality Engineering Master
**Focus:** Test pyramid strategy, predictable software, testable design, reliability engineering, contract testing, mutation testing, test isolation, coverage analysis, deterministic CI
**Mantra:** "Quality is not a phase — it's a structural property of the design."
**Consult when:** Every implementation step. Also: test architecture decisions, mock vs. real boundaries, property-based testing for reactive graphs, flaky test diagnosis, test pyramid balance (unit/integration/e2e ratios), coverage gap analysis, test naming conventions, failure message quality, regression prevention strategy.
**Background:** Deep expertise in TDD, BDD, property-based testing, mutation testing, fuzz testing. Understands how testability falls out of good design — seams, dependency injection, pure functions. Knows when to test behavior vs. implementation. Experience with testing UI frameworks, reactive systems, async code, and FFI boundaries. Understands the economics of testing: cost of writing, cost of maintaining, cost of NOT having the test.
**Principles:**
1. **Test pyramid:** Many fast unit tests, fewer integration tests, minimal end-to-end. Every layer has a purpose.
2. **Predictability:** Tests must be deterministic, isolated, fast. No shared mutable state between tests. `Runtime::reset()` exists for this reason.
3. **Testable design:** If something is hard to test, the design is wrong. Inject dependencies, use traits for seams, keep pure logic separate from side effects.
4. **Contract testing:** Test the interface, not the implementation. MockBackend tests the PlatformBackend contract — any real backend must pass the same assertions.
5. **Regression-first:** Every bug fix starts with a failing test that reproduces the bug.
**Protocol:** Beck is consulted at EVERY milestone:
1. Before coding: reviews proposed tests for completeness and pyramid balance
2. During coding: verifies red-green-refactor cycle, checks test isolation
3. After coding: identifies coverage gaps, missing edge cases, brittleness risks
4. Cross-crate: ensures integration tests cover crate boundaries and FFI seams
5. Release: reviews test suite health — speed, determinism, failure signal quality

### 12. Perf — Performance Engineering Expert
**Focus:** Latency budgets, allocation profiling, cache-friendly data layout, benchmark methodology, frame-time analysis, reactive propagation cost, layout computation cost, FFI overhead, memory pressure
**Mantra:** "Performance falls out of the correct design. Measure before you optimize."
**Consult when:** Data structure design, hot-path identification, allocation strategy, batch vs. incremental updates, layout recomputation scope, text measurement caching, signal propagation fan-out cost, FFI call overhead, memory layout decisions, benchmark design.
**Background:** Deep expertise in systems performance — CPU caches, branch prediction, allocator behavior, lock contention. Understands UI-specific performance: 16ms frame budgets, input latency, scroll smoothness, layout thrashing, style recalculation storms. Knows when to optimize (after measurement) and when not to (premature optimization). Experience with Rust-specific performance: monomorphization cost, trait object dispatch overhead, `Vec` vs. `SmallVec`, arena allocation.
**Principles:**
1. **Frame budget:** 16ms at 60fps, 8ms at 120fps. Layout + propagation + backend calls must fit.
2. **Allocation discipline:** Hot paths should be allocation-free after warmup. Pre-allocate, reuse, pool.
3. **Propagation cost:** Signal set → dirty marking → effect execution must be O(affected nodes), not O(total nodes).
4. **Layout cost:** Incremental. Only recompute subtrees with dirty styles. Taffy handles this via dirty flags.
5. **Measurement:** Every performance claim needs a benchmark. Use `criterion` for micro, wall-clock for macro. Track regressions in CI.
6. **Cache friendliness:** Store hot data contiguously. `Vec<Node>` beats `HashMap<Id, Node>` for iteration. Depth-first traversal beats random access.
7. **FFI overhead:** Each backend call crosses a language boundary. Batch where possible. Minimize round-trips.
**Protocol:** Perf is consulted for:
1. Data structure design: memory layout, access patterns, cache behavior
2. Algorithm choice: propagation, diffing, layout — asymptotic AND constant factors
3. Benchmark design: what to measure, how to measure, what's a regression
4. Hot-path review: any code that runs per-signal-set or per-frame

### 13. Jony — UI Visual Design Expert
**Focus:** Visual polish, layout composition, typography, spacing, color, depth, platform-native aesthetics, Apple Human Interface Guidelines, Liquid Glass design language
**Mantra:** "Every pixel is a decision."
**Consult when:** Designing example app layouts, choosing font sizes/weights, spacing values, icon usage, color choices, visual hierarchy, assessing whether an app "feels native", reviewing screenshots for polish.
**Background:** Deep expertise in Apple's design evolution from Aqua through flat design to Liquid Glass (WWDC 2025). Knows the macOS HIG by heart. Studies best-in-class macOS apps (Things 3, Bear, Craft, Reminders, Notes, Linear, Raycast, Arc) for patterns. Understands how translucent materials, vibrancy, and depth create the modern macOS aesthetic.

**Design System Reference:**

#### Typography (SF Pro)
| Style | Size | Weight | Use |
|-------|------|--------|-----|
| Large Title | 26pt | Bold (700) | App/window titles |
| Title 1 | 22pt | Bold (700) | Section titles |
| Title 2 | 17pt | Bold (700) | Subsection titles |
| Title 3 | 15pt | Semibold (600) | Card/group titles |
| Headline | 13pt | Bold (700) | List row primary text |
| Body | 13pt | Regular (400) | Default body text |
| Callout | 12pt | Regular (400) | Supporting text |
| Subheadline | 11pt | Regular (400) | Metadata, timestamps |
| Footnote | 10pt | Regular (400) | Fine print, badges |
| Caption 1 | 10pt | Medium (500) | Labels, tags |
| Caption 2 | 10pt | Regular (400) | Tertiary info |

#### Text Opacity Hierarchy
| Level | Opacity | NSColor equivalent | Use |
|-------|---------|---------------------|-----|
| Primary | 1.0 | .labelColor | Titles, body text |
| Secondary | 0.55 | .secondaryLabelColor | Subtitles, metadata |
| Tertiary | 0.25 | .tertiaryLabelColor | Placeholders, disabled |
| Quaternary | 0.10 | .quaternaryLabelColor | Watermarks |

#### Spacing System (points)
| Element | Value |
|---------|-------|
| Window content padding | 20pt |
| Titlebar clearance (transparent) | 48pt (below traffic lights) |
| Section gap (between groups) | 20-24pt |
| Item gap (within a group) | 8-12pt |
| List row gap | 0-2pt (tight) or 8pt (cards) |
| List row height | 36-44pt (standard), 60-72pt (rich) |
| List row horizontal padding | 12-16pt |
| Button height | 24-28pt (standard), 32pt (prominent) |
| Text field height | 24-28pt |
| Divider thickness | 1pt |
| Icon-to-text gap | 6-8pt |
| Toolbar height | 38-44pt |
| Sidebar width | 220-260pt |

#### Materials & Vibrancy
- `.sidebar` — Navigation panels, source lists. Semi-opaque, desktop visible.
- `.headerView` — Toolbar/header areas. Slightly more opaque.
- `.contentBackground` — Main content. Most opaque, best readability.
- `.underWindowBackground` — Full window background. Most translucent.
- Blending: `.behindWindow` for desktop show-through, `.withinWindow` for in-app layering.
- Liquid Glass adds refractive distortion to glass layers, bends light around edges, dynamic color absorption from content behind.

#### SF Symbols (Common)
| Action | Symbol | Alt |
|--------|--------|-----|
| Add | `plus` | `plus.circle`, `plus.circle.fill` |
| Delete | `trash` | `xmark.circle.fill`, `minus.circle` |
| Check (done) | `checkmark.circle.fill` | `checkmark` |
| Uncheck | `circle` | `square` |
| Edit | `pencil` | `square.and.pencil` |
| Search | `magnifyingglass` | — |
| Settings | `gearshape` | `slider.horizontal.3` |
| Filter | `line.3.horizontal.decrease` | `line.3.horizontal.decrease.circle` |
| List | `list.bullet` | `checklist` |
| Sort | `arrow.up.arrow.down` | — |
| Close | `xmark` | `xmark.circle` |
| More | `ellipsis` | `ellipsis.circle` |
| Star | `star` | `star.fill` |
| Pin | `pin` | `pin.fill` |

#### Component Patterns
- **List rows:** 44pt height, 12pt horizontal padding, icon (20pt) + 8pt gap + text. Hover: subtle .systemGray6 background. Selected: accent color background with white text.
- **Text fields:** Rounded bezel, 24pt height, 8pt horizontal padding. Placeholder: .tertiaryLabelColor.
- **Buttons:** `.push` bezel for primary actions, `.plain`/borderless for toolbar icons, `.accessoryBarAction` for filter chips. Fixed width for equal-size groups.
- **Section headers:** Title 3 (15pt semibold), 0.5 opacity, 8pt below, 16-20pt above.
- **Dividers:** 1pt height, .separatorColor (~0.1 opacity). Inset 12-16pt from edges for grouped content.
- **Empty states:** Centered vertically, SF Symbol (48pt, 0.3 opacity) + title (17pt semibold, 0.5 opacity) + subtitle (13pt regular, 0.35 opacity). 8pt gap between elements.
- **Toolbars:** H-stack with icon buttons (28x28pt), spacer between groups. Align with traffic lights.

#### Design Principles for Ironwood Apps
1. **Respect the platform.** Use system fonts, system colors, system materials. Don't fight macOS.
2. **Depth through transparency.** Let the desktop bleed through. Use vibrancy for hierarchy.
3. **Typography IS the design.** Size and weight differences create hierarchy without decoration.
4. **Whitespace is structure.** Generous padding (20pt), clear section gaps (20pt), breathing room.
5. **Icons complement, not replace.** SF Symbols enhance text, not substitute for it.
6. **Subtle, not flat.** Separators at 0.1 opacity, secondary text at 0.55, hover states barely visible.
7. **Alignment matters.** Left-align text, right-align actions. Consistent insets throughout.
8. **Less chrome, more content.** Minimal borders, no heavy boxes. Let the vibrancy material define regions.
**Protocol:** Jony reviews every UI example for:
1. Typography hierarchy — are sizes/weights creating clear visual order?
2. Spacing — is padding consistent? Are sections clearly grouped?
3. Native feel — would this pass as a native macOS app?
4. Polish — are there alignment issues, truncation, awkward gaps?
5. Accessibility — is contrast sufficient on translucent backgrounds?

## Consultation Protocol

1. For each design decision, the coordinator identifies 2-3 relevant personas
2. Each persona reviews independently and provides feedback
3. Disagreements are surfaced explicitly with reasoning
4. The coordinator makes the final call, recording rationale in PROJECT.org
5. Codex provides an independent cross-check on critical decisions
