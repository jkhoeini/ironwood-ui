use std::any::Any;
use std::marker::PhantomData;

use crate::runtime::{Runtime, SignalId};

#[derive(Debug)]
pub struct Signal<T: 'static> {
    pub(crate) id: SignalId,
    _marker: PhantomData<T>,
}

impl<T: 'static> Clone for Signal<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Signal<T> {}

impl<T: Any + Clone + 'static> Signal<T> {
    pub fn new(id: SignalId) -> Self {
        Self {
            id,
            _marker: PhantomData,
        }
    }

    pub fn get(&self) -> T {
        Runtime::with(|rt| rt.get_signal::<T>(self.id))
    }

    pub fn set(&self, value: T) {
        Runtime::with(|rt| rt.set_signal(self.id, value));
    }

    pub fn update(&self, f: impl FnOnce(&T) -> T) {
        Runtime::with(|rt| rt.update_signal::<T>(self.id, f));
    }

    pub fn update_mut(&self, f: impl FnOnce(&mut T)) {
        Runtime::with(|rt| rt.update_signal_mut::<T>(self.id, f));
    }
}

#[derive(Debug)]
pub struct ReadSignal<T: 'static> {
    pub(crate) id: SignalId,
    _marker: PhantomData<T>,
}

impl<T: 'static> Clone for ReadSignal<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for ReadSignal<T> {}

impl<T: Any + Clone + 'static> ReadSignal<T> {
    pub fn from_signal(signal: &Signal<T>) -> Self {
        Self {
            id: signal.id,
            _marker: PhantomData,
        }
    }

    pub fn get(&self) -> T {
        Runtime::with(|rt| rt.get_signal::<T>(self.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_wrapper_get_set() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(42i32)));
        assert_eq!(sig.get(), 42);
        sig.set(100);
        assert_eq!(sig.get(), 100);
    }

    #[test]
    fn signal_update_closure() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(5i32)));
        sig.update(|v| v * 2);
        assert_eq!(sig.get(), 10);
    }

    #[test]
    fn read_signal_is_readonly() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(7i32)));
        let read = ReadSignal::from_signal(&sig);
        assert_eq!(read.get(), 7);
        sig.set(99);
        assert_eq!(read.get(), 99);
    }
}
