use std::any::Any;
use std::marker::PhantomData;

use crate::runtime::{MemoId, Runtime};

#[derive(Debug)]
pub struct Memo<T: 'static> {
    pub(crate) id: MemoId,
    _marker: PhantomData<T>,
}

impl<T: 'static> Clone for Memo<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Memo<T> {}

impl<T: Any + Clone + 'static> Memo<T> {
    pub fn new(id: MemoId) -> Self {
        Self {
            id,
            _marker: PhantomData,
        }
    }

    pub fn get(&self) -> T {
        Runtime::with(|rt| rt.get_memo::<T>(self.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::Signal;

    #[test]
    fn memo_caches_and_recomputes() {
        Runtime::reset();
        let sig = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(3i32)));
        let memo = Memo::<i32>::new(Runtime::with(|rt| {
            rt.create_memo(move || sig.get() * 10)
        }));
        assert_eq!(memo.get(), 30);
        sig.set(5);
        assert_eq!(memo.get(), 50);
    }

    #[test]
    fn memo_tracks_multiple_signals() {
        Runtime::reset();
        let a = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(1i32)));
        let b = Signal::<i32>::new(Runtime::with(|rt| rt.create_signal(2i32)));
        let memo = Memo::<i32>::new(Runtime::with(|rt| {
            rt.create_memo(move || a.get() + b.get())
        }));
        assert_eq!(memo.get(), 3);
        a.set(10);
        assert_eq!(memo.get(), 12);
        b.set(20);
        assert_eq!(memo.get(), 30);
    }
}
