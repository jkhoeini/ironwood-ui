use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_VIEW_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ViewId(pub u64);

impl ViewId {
    pub const ROOT: ViewId = ViewId(0);

    pub fn next() -> Self {
        ViewId(NEXT_VIEW_ID.fetch_add(1, Ordering::Relaxed))
    }

    pub fn is_root(self) -> bool {
        self.0 == 0
    }
}

impl fmt::Display for ViewId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ViewId({})", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn unique_ids() {
        let ids: HashSet<ViewId> = (0..1000).map(|_| ViewId::next()).collect();
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn root_is_zero() {
        assert!(ViewId::ROOT.is_root());
        assert!(!ViewId::next().is_root());
    }
}
