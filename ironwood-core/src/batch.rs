use crate::runtime::Runtime;

pub fn batch(f: impl FnOnce()) {
    Runtime::with(|rt| rt.batch(f));
}

#[cfg(test)]
mod tests {
    use crate::runtime::Runtime;
    use crate::signal::Signal;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn batch_defers_effects() {
        Runtime::reset();
        let a = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let b = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let fire_count = Rc::new(Cell::new(0u32));
        let fire_clone = fire_count.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                let _ = a.get();
                let _ = b.get();
                fire_clone.set(fire_clone.get() + 1);
            });
        });

        assert_eq!(fire_count.get(), 1);

        Runtime::with(|rt| {
            rt.batch(|| {
                a.set(1);
                b.set(2);
            });
        });

        assert_eq!(fire_count.get(), 2);
    }

    #[test]
    fn nested_batch_inherits_outer() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(0i32)));
        let counter = Rc::new(Cell::new(0u32));
        let counter_clone = counter.clone();

        Runtime::with(|rt| {
            rt.create_effect(move || {
                let _ = sig.get();
                counter_clone.set(counter_clone.get() + 1);
            });
        });

        assert_eq!(counter.get(), 1);

        Runtime::with(|rt| {
            rt.batch(|| {
                sig.set(1);
                Runtime::with(|rt2| {
                    rt2.batch(|| {
                        sig.set(2);
                    });
                });
            });
        });

        assert_eq!(counter.get(), 2);
    }
}
