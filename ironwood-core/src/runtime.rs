use std::any::Any;
use std::cell::Cell;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SignalId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MemoId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EffectId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subscriber {
    Memo(MemoId),
    Effect(EffectId),
}

pub(crate) struct SignalNode {
    pub value: Box<dyn Any>,
    pub subscribers: Vec<Subscriber>,
}

pub(crate) struct MemoNode {
    pub compute: Box<dyn FnMut() -> Box<dyn Any>>,
    pub value: Option<Box<dyn Any>>,
    pub dirty: bool,
    pub sources: Vec<SignalId>,
    pub memo_sources: Vec<MemoId>,
    pub subscribers: Vec<Subscriber>,
    pub depth: u32,
    pub disposed: bool,
}

pub(crate) struct EffectNode {
    pub callback: Box<dyn FnMut()>,
    pub sources: Vec<SignalId>,
    pub memo_sources: Vec<MemoId>,
    pub depth: u32,
    pub disposed: bool,
}

pub struct Runtime {
    pub(crate) signals: Vec<SignalNode>,
    pub(crate) memos: Vec<MemoNode>,
    pub(crate) effects: Vec<EffectNode>,
    pub(crate) tracking_stack: Vec<Subscriber>,
    pub(crate) tracking_sources: Vec<SignalId>,
    pub(crate) tracking_memo_sources: Vec<MemoId>,
    pub(crate) batching: bool,
    pub(crate) pending_effects: Vec<EffectId>,
    pub(crate) pending_memos: Vec<MemoId>,
    pub(crate) mounting: bool,
    pub(crate) propagation_depth: u32,
}

impl Runtime {
    fn new() -> Self {
        Self {
            signals: Vec::new(),
            memos: Vec::new(),
            effects: Vec::new(),
            tracking_stack: Vec::new(),
            tracking_sources: Vec::new(),
            tracking_memo_sources: Vec::new(),
            batching: false,
            pending_effects: Vec::new(),
            pending_memos: Vec::new(),
            mounting: false,
            propagation_depth: 0,
        }
    }

    pub fn create_signal<T: Any + 'static>(&mut self, value: T) -> SignalId {
        let id = SignalId(self.signals.len());
        self.signals.push(SignalNode {
            value: Box::new(value),
            subscribers: Vec::new(),
        });
        id
    }

    pub fn get_signal<T: Any + Clone>(&mut self, id: SignalId) -> T {
        if let Some(subscriber) = self.tracking_stack.last().copied() {
            let subs = &mut self.signals[id.0].subscribers;
            if !subs.contains(&subscriber) {
                subs.push(subscriber);
                self.tracking_sources.push(id);
            }
        }
        self.signals[id.0]
            .value
            .downcast_ref::<T>()
            .expect("Signal type mismatch")
            .clone()
    }

    pub fn set_signal<T: Any + 'static>(&mut self, id: SignalId, value: T) {
        self.signals[id.0].value = Box::new(value);
        self.notify_subscribers(id);
    }

    pub fn update_signal<T: Any + Clone + 'static>(
        &mut self,
        id: SignalId,
        f: impl FnOnce(&T) -> T,
    ) {
        let old = self.signals[id.0]
            .value
            .downcast_ref::<T>()
            .expect("Signal type mismatch")
            .clone();
        let new_val = f(&old);
        self.set_signal(id, new_val);
    }

    pub fn update_signal_mut<T: Any + 'static>(
        &mut self,
        id: SignalId,
        f: impl FnOnce(&mut T),
    ) {
        let value = self.signals[id.0]
            .value
            .downcast_mut::<T>()
            .expect("Signal type mismatch");
        f(value);
        self.notify_subscribers(id);
    }

    pub fn create_memo<T: Any + Clone + 'static>(
        &mut self,
        mut compute: impl FnMut() -> T + 'static,
    ) -> MemoId {
        let id = MemoId(self.memos.len());
        let boxed_compute = Box::new(move || -> Box<dyn Any> { Box::new(compute()) });
        self.memos.push(MemoNode {
            compute: boxed_compute,
            value: None,
            dirty: true,
            sources: Vec::new(),
            memo_sources: Vec::new(),
            subscribers: Vec::new(),
            depth: 0,
            disposed: false,
        });
        self.recompute_memo(id);
        id
    }

    pub fn get_memo<T: Any + Clone>(&mut self, id: MemoId) -> T {
        if self.memos[id.0].disposed {
            panic!("Attempted to read disposed memo");
        }
        if self.memos[id.0].dirty {
            self.recompute_memo(id);
        }
        if let Some(subscriber) = self.tracking_stack.last().copied() {
            let subs = &mut self.memos[id.0].subscribers;
            if !subs.contains(&subscriber) {
                subs.push(subscriber);
                self.tracking_memo_sources.push(id);
            }
        }
        self.memos[id.0]
            .value
            .as_ref()
            .expect("Memo has no cached value")
            .downcast_ref::<T>()
            .expect("Memo type mismatch")
            .clone()
    }

    fn recompute_memo(&mut self, id: MemoId) {
        if self.memos[id.0].disposed {
            return;
        }
        let old_sources = std::mem::take(&mut self.memos[id.0].sources);
        for src in &old_sources {
            self.signals[src.0]
                .subscribers
                .retain(|s| *s != Subscriber::Memo(id));
        }
        let old_memo_sources = std::mem::take(&mut self.memos[id.0].memo_sources);
        for src in &old_memo_sources {
            self.memos[src.0]
                .subscribers
                .retain(|s| *s != Subscriber::Memo(id));
        }

        let saved_sources = std::mem::take(&mut self.tracking_sources);
        let saved_memo_sources = std::mem::take(&mut self.tracking_memo_sources);
        self.tracking_stack.push(Subscriber::Memo(id));

        let mut compute = std::mem::replace(
            &mut self.memos[id.0].compute,
            Box::new(|| Box::new(()) as Box<dyn Any>),
        );
        let value = compute();
        self.memos[id.0].compute = compute;

        self.tracking_stack.pop();

        let captured_sources = std::mem::replace(&mut self.tracking_sources, saved_sources);
        let captured_memo_sources = std::mem::replace(&mut self.tracking_memo_sources, saved_memo_sources);

        let max_memo_depth = captured_memo_sources
            .iter()
            .map(|m| self.memos[m.0].depth)
            .max()
            .unwrap_or(0);

        self.memos[id.0].value = Some(value);
        self.memos[id.0].dirty = false;
        self.memos[id.0].sources = captured_sources;
        self.memos[id.0].memo_sources = captured_memo_sources;
        self.memos[id.0].depth = max_memo_depth + 1;
    }

    pub fn create_effect(&mut self, mut callback: impl FnMut() + 'static) -> EffectId {
        let id = EffectId(self.effects.len());
        self.effects.push(EffectNode {
            callback: Box::new(move || callback()),
            sources: Vec::new(),
            memo_sources: Vec::new(),
            depth: 0,
            disposed: false,
        });
        self.run_effect(id);
        id
    }

    fn run_effect(&mut self, id: EffectId) {
        if self.effects[id.0].disposed {
            return;
        }
        let old_sources = std::mem::take(&mut self.effects[id.0].sources);
        for src in &old_sources {
            self.signals[src.0]
                .subscribers
                .retain(|s| *s != Subscriber::Effect(id));
        }
        let old_memo_sources = std::mem::take(&mut self.effects[id.0].memo_sources);
        for src in &old_memo_sources {
            self.memos[src.0]
                .subscribers
                .retain(|s| *s != Subscriber::Effect(id));
        }

        let saved_sources = std::mem::take(&mut self.tracking_sources);
        let saved_memo_sources = std::mem::take(&mut self.tracking_memo_sources);
        self.tracking_stack.push(Subscriber::Effect(id));

        let mut callback = std::mem::replace(
            &mut self.effects[id.0].callback,
            Box::new(|| {}),
        );
        callback();
        self.effects[id.0].callback = callback;

        self.tracking_stack.pop();

        let captured_sources = std::mem::replace(&mut self.tracking_sources, saved_sources);
        let captured_memo_sources = std::mem::replace(&mut self.tracking_memo_sources, saved_memo_sources);

        let max_memo_depth = captured_memo_sources
            .iter()
            .map(|m| self.memos[m.0].depth)
            .max()
            .unwrap_or(0);

        self.effects[id.0].sources = captured_sources;
        self.effects[id.0].memo_sources = captured_memo_sources;
        self.effects[id.0].depth = max_memo_depth + 1;
    }

    fn notify_subscribers(&mut self, signal_id: SignalId) {
        self.propagation_depth += 1;
        if self.propagation_depth > 100 {
            self.propagation_depth = 0;
            panic!(
                "Circular dependency detected: propagation depth exceeded 100 \
                 (signal {:?} triggered a cycle)",
                signal_id
            );
        }

        let subscribers = self.signals[signal_id.0].subscribers.clone();

        let mut dirty_memos = Vec::new();
        let mut triggered_effects = Vec::new();

        // BFS through the subscriber graph to mark all transitive dependents
        let mut queue: Vec<Subscriber> = subscribers;
        while let Some(sub) = queue.pop() {
            match sub {
                Subscriber::Memo(memo_id) => {
                    if !self.memos[memo_id.0].disposed && !self.memos[memo_id.0].dirty {
                        self.memos[memo_id.0].dirty = true;
                        dirty_memos.push(memo_id);
                        queue.extend(self.memos[memo_id.0].subscribers.clone());
                    }
                }
                Subscriber::Effect(effect_id) => {
                    if !self.effects[effect_id.0].disposed {
                        triggered_effects.push(effect_id);
                    }
                }
            }
        }

        if self.batching || self.mounting {
            self.pending_memos.extend(dirty_memos);
            self.pending_effects.extend(triggered_effects);
            self.propagation_depth -= 1;
            return;
        }

        let mut seen = HashSet::new();
        let mut unique_effects: Vec<EffectId> = Vec::new();
        for eid in triggered_effects {
            if seen.insert(eid) {
                unique_effects.push(eid);
            }
        }
        unique_effects.sort_by_key(|eid| self.effects[eid.0].depth);

        for eid in unique_effects {
            self.run_effect(eid);
        }

        self.propagation_depth -= 1;
    }

    pub fn batch(&mut self, f: impl FnOnce()) {
        if self.batching {
            f();
            return;
        }
        self.batching = true;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        self.batching = false;
        self.flush_pending();
        if let Err(e) = result {
            std::panic::resume_unwind(e);
        }
    }

    pub(crate) fn flush_pending(&mut self) {
        let effects = std::mem::take(&mut self.pending_effects);
        self.pending_memos.clear();

        let mut seen = HashSet::new();
        let mut unique_effects: Vec<EffectId> = Vec::new();
        for eid in effects {
            if seen.insert(eid) {
                unique_effects.push(eid);
            }
        }
        unique_effects.sort_by_key(|eid| self.effects[eid.0].depth);

        for eid in unique_effects {
            self.run_effect(eid);
        }
    }

    pub fn dispose_effect(&mut self, id: EffectId) {
        if id.0 < self.effects.len() {
            self.effects[id.0].disposed = true;
            let sources = std::mem::take(&mut self.effects[id.0].sources);
            for src in sources {
                self.signals[src.0]
                    .subscribers
                    .retain(|s| *s != Subscriber::Effect(id));
            }
            let memo_sources = std::mem::take(&mut self.effects[id.0].memo_sources);
            for src in memo_sources {
                self.memos[src.0]
                    .subscribers
                    .retain(|s| *s != Subscriber::Effect(id));
            }
        }
    }

    pub fn dispose_memo(&mut self, id: MemoId) {
        if id.0 < self.memos.len() {
            self.memos[id.0].disposed = true;
            let sources = std::mem::take(&mut self.memos[id.0].sources);
            for src in sources {
                self.signals[src.0]
                    .subscribers
                    .retain(|s| *s != Subscriber::Memo(id));
            }
            let memo_sources = std::mem::take(&mut self.memos[id.0].memo_sources);
            for src in memo_sources {
                self.memos[src.0]
                    .subscribers
                    .retain(|s| *s != Subscriber::Memo(id));
            }
        }
    }
}

thread_local! {
    static RUNTIME_PTR: Cell<*mut Runtime> = const { Cell::new(std::ptr::null_mut()) };
}

impl Runtime {
    /// Initialize and access the thread-local runtime. The first call on a thread
    /// allocates the Runtime on the heap and stores the pointer. Subsequent calls
    /// (including re-entrant calls from effect/memo callbacks) reuse the same pointer.
    pub fn with<R>(f: impl FnOnce(&mut Runtime) -> R) -> R {
        RUNTIME_PTR.with(|cell| {
            let ptr = cell.get();
            if ptr.is_null() {
                let rt = Box::into_raw(Box::new(Runtime::new()));
                cell.set(rt);
                let result = f(unsafe { &mut *rt });
                result
            } else {
                f(unsafe { &mut *ptr })
            }
        })
    }

    /// Reset the runtime. Creates a fresh runtime, replacing the old one.
    /// Primarily used for test isolation.
    pub fn reset() {
        RUNTIME_PTR.with(|cell| {
            let old = cell.get();
            if !old.is_null() {
                unsafe { drop(Box::from_raw(old)) };
            }
            let rt = Box::into_raw(Box::new(Runtime::new()));
            cell.set(rt);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_get_set_roundtrip() {
        Runtime::reset();
        Runtime::with(|rt| {
            let s = rt.create_signal(42i32);
            assert_eq!(rt.get_signal::<i32>(s), 42);
            rt.set_signal(s, 99i32);
            assert_eq!(rt.get_signal::<i32>(s), 99);
        });
    }

    #[test]
    fn signal_update() {
        Runtime::reset();
        Runtime::with(|rt| {
            let s = rt.create_signal(10i32);
            rt.update_signal::<i32>(s, |v| v + 5);
            assert_eq!(rt.get_signal::<i32>(s), 15);
        });
    }

    #[test]
    fn diamond_dependency_single_effect_run() {
        use crate::signal::Signal;
        use crate::memo::Memo;
        use std::cell::Cell;
        use std::rc::Rc;

        Runtime::reset();
        let s = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(1i32)));
        let a = Memo::<i32>::new(Runtime::with(|rt| rt.create_memo(move || s.get() * 2)));
        let b = Memo::<i32>::new(Runtime::with(|rt| rt.create_memo(move || s.get() + 10)));
        let fire_count = Rc::new(Cell::new(0u32));
        let fc = fire_count.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                let _va = a.get();
                let _vb = b.get();
                fc.set(fc.get() + 1);
            });
        });

        assert_eq!(fire_count.get(), 1); // initial
        s.set(2);
        assert_eq!(fire_count.get(), 2, "Diamond dep should fire effect exactly once");
    }

    #[test]
    fn memo_chain_three_deep() {
        use crate::signal::Signal;
        use crate::memo::Memo;

        Runtime::reset();
        let s = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(1i32)));
        let a = Memo::<i32>::new(Runtime::with(|rt| rt.create_memo(move || s.get() + 1)));
        let b = Memo::<i32>::new(Runtime::with(|rt| rt.create_memo(move || a.get() + 1)));
        let c = Memo::<i32>::new(Runtime::with(|rt| rt.create_memo(move || b.get() + 1)));

        assert_eq!(c.get(), 4); // 1+1+1+1
        s.set(10);
        assert_eq!(c.get(), 13); // 10+1+1+1
    }

    #[test]
    fn self_triggering_effect_runs_once() {
        use crate::signal::Signal;

        Runtime::reset();
        let s = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));

        Runtime::with(|rt| {
            rt.create_effect(move || {
                let val = s.get();
                if val < 1 {
                    s.set(val + 1);
                }
            });
        });

        assert_eq!(s.get(), 1, "Self-triggering effect should settle after one cycle");
    }

    #[test]
    fn set_signal_during_effect_propagates() {
        use crate::signal::Signal;
        use std::cell::Cell;
        use std::rc::Rc;

        Runtime::reset();
        let x = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let y = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let y_observed = Rc::new(Cell::new(0i32));
        let yo = y_observed.clone();

        // Effect A: reads x, writes y
        Runtime::with(|rt| {
            rt.create_effect(move || {
                let val = x.get();
                y.set(val * 10);
            });
        });

        // Effect B: reads y
        Runtime::with(|rt| {
            rt.create_effect(move || {
                yo.set(y.get());
            });
        });

        assert_eq!(y_observed.get(), 0);
        x.set(5);
        assert_eq!(y_observed.get(), 50, "Effect B should see y=50 after x=5");
    }

    #[test]
    fn batch_with_memo_and_effect() {
        use crate::signal::Signal;
        use crate::memo::Memo;
        use std::cell::Cell;
        use std::rc::Rc;

        Runtime::reset();
        let s = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(1i32)));
        let m = Memo::<i32>::new(Runtime::with(|rt| rt.create_memo(move || s.get() * 10)));
        let observed = Rc::new(Cell::new(0i32));
        let obs = observed.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                obs.set(m.get());
            });
        });

        assert_eq!(observed.get(), 10);

        Runtime::with(|rt| {
            rt.batch(|| {
                s.set(5);
            });
        });

        assert_eq!(observed.get(), 50, "After batch, effect should see fresh memo value");
    }
}
