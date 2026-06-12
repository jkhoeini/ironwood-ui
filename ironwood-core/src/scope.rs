use crate::runtime::{EffectId, MemoId, Runtime, SignalId};

pub struct Scope {
    signals: Vec<SignalId>,
    memos: Vec<MemoId>,
    effects: Vec<EffectId>,
    children: Vec<Scope>,
    cleanups: Vec<Box<dyn FnOnce()>>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            signals: Vec::new(),
            memos: Vec::new(),
            effects: Vec::new(),
            children: Vec::new(),
            cleanups: Vec::new(),
        }
    }

    pub fn track_signal(&mut self, id: SignalId) {
        self.signals.push(id);
    }

    pub fn track_memo(&mut self, id: MemoId) {
        self.memos.push(id);
    }

    pub fn track_effect(&mut self, id: EffectId) {
        self.effects.push(id);
    }

    pub fn child(&mut self) -> &mut Scope {
        self.children.push(Scope::new());
        self.children.last_mut().unwrap()
    }

    pub fn on_cleanup(&mut self, f: impl FnOnce() + 'static) {
        self.cleanups.push(Box::new(f));
    }

    pub fn take_child(&mut self) -> Scope {
        self.children.pop().unwrap_or_else(Scope::new)
    }

    pub fn add_child(&mut self, child: Scope) {
        self.children.push(child);
    }

    pub fn dispose(self) {
        drop(self);
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let children = std::mem::take(&mut self.children);
        drop(children);

        Runtime::with(|rt| {
            for &eid in &self.effects {
                rt.dispose_effect(eid);
            }
            for &mid in &self.memos {
                rt.dispose_memo(mid);
            }
        });

        let cleanups = std::mem::take(&mut self.cleanups);
        for cleanup in cleanups {
            cleanup();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::Signal;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn scope_disposes_effects_on_drop() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let counter = Rc::new(Cell::new(0u32));

        {
            let mut scope = Scope::new();
            let counter_clone = counter.clone();
            let eid = Runtime::with(|rt| {
                rt.create_effect(move || {
                    let _ = sig.get();
                    counter_clone.set(counter_clone.get() + 1);
                })
            });
            scope.track_effect(eid);
            assert_eq!(counter.get(), 1);

            sig.set(1);
            assert_eq!(counter.get(), 2);
        }

        sig.set(2);
        assert_eq!(counter.get(), 2);
    }

    #[test]
    fn child_scope_independent_of_parent() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let counter = Rc::new(Cell::new(0u32));

        {
            let mut parent = Scope::new();
            let child_scope = parent.child();
            let counter_clone = counter.clone();
            let eid = Runtime::with(|rt| {
                rt.create_effect(move || {
                    let _ = sig.get();
                    counter_clone.set(counter_clone.get() + 1);
                })
            });
            child_scope.track_effect(eid);

            sig.set(1);
            assert_eq!(counter.get(), 2);

            drop(parent);
        }

        sig.set(2);
        assert_eq!(counter.get(), 2);
    }

    #[test]
    fn cleanup_runs_on_drop() {
        Runtime::reset();
        let ran = Rc::new(Cell::new(false));
        let ran_clone = ran.clone();

        {
            let mut scope = Scope::new();
            scope.on_cleanup(move || ran_clone.set(true));
            assert!(!ran.get());
        }

        assert!(ran.get());
    }
}
