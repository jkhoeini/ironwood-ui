use crate::runtime::{EffectId, Runtime};

pub struct Effect {
    pub(crate) id: EffectId,
}

impl Effect {
    pub fn new(id: EffectId) -> Self {
        Self { id }
    }

    pub fn dispose(&self) {
        Runtime::with(|rt| rt.dispose_effect(self.id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::Signal;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn effect_fires_on_signal_change() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let counter = Rc::new(Cell::new(0u32));
        let counter_clone = counter.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                let _val = sig.get();
                counter_clone.set(counter_clone.get() + 1);
            });
        });

        assert_eq!(counter.get(), 1);
        sig.set(1);
        assert_eq!(counter.get(), 2);
        sig.set(2);
        assert_eq!(counter.get(), 3);
    }

    #[test]
    fn effect_tracks_new_dependencies() {
        Runtime::reset();
        let toggle = Signal::<bool>::new(Runtime::with(|rt| rt.create_signal(true)));
        let a = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(1i32)));
        let b = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(2i32)));
        let counter = Rc::new(Cell::new(0u32));
        let counter_clone = counter.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                if toggle.get() {
                    let _ = a.get();
                } else {
                    let _ = b.get();
                }
                counter_clone.set(counter_clone.get() + 1);
            });
        });

        assert_eq!(counter.get(), 1);

        a.set(10);
        assert_eq!(counter.get(), 2);

        // b shouldn't trigger because toggle is true
        b.set(20);
        assert_eq!(counter.get(), 2);
    }

    #[test]
    fn effect_conditional_dep_switch_both_directions() {
        Runtime::reset();
        let toggle = Signal::<bool>::new(Runtime::with(|rt| rt.create_signal(true)));
        let a = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(1i32)));
        let b = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(2i32)));
        let counter = Rc::new(Cell::new(0u32));
        let cc = counter.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                if toggle.get() {
                    let _ = a.get();
                } else {
                    let _ = b.get();
                }
                cc.set(cc.get() + 1);
            });
        });

        assert_eq!(counter.get(), 1);

        // Switch to false branch
        toggle.set(false);
        assert_eq!(counter.get(), 2);

        // Now b should trigger, a should not
        b.set(20);
        assert_eq!(counter.get(), 3, "b change should fire after toggle=false");

        a.set(10);
        assert_eq!(counter.get(), 3, "a change should NOT fire after toggle=false");

        // Switch back to true
        toggle.set(true);
        assert_eq!(counter.get(), 4);

        a.set(100);
        assert_eq!(counter.get(), 5, "a change should fire after toggle=true again");

        b.set(200);
        assert_eq!(counter.get(), 5, "b change should NOT fire after toggle=true again");
    }

    #[test]
    fn effect_dispose_stops_firing() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let counter = Rc::new(Cell::new(0u32));
        let counter_clone = counter.clone();

        let eid = Runtime::with(|rt| {
            rt.create_effect(move || {
                let _ = sig.get();
                counter_clone.set(counter_clone.get() + 1);
            })
        });

        assert_eq!(counter.get(), 1);
        let effect = Effect::new(eid);
        effect.dispose();

        sig.set(1);
        assert_eq!(counter.get(), 1);
    }
}
