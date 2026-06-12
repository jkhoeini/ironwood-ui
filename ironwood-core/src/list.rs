use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, PartialEq)]
pub enum DiffOp<K> {
    Insert { index: usize, key: K },
    Remove { key: K },
    Move { key: K, to: usize },
}

pub fn diff<K: Hash + Eq + Clone>(old_keys: &[K], new_keys: &[K]) -> Vec<DiffOp<K>> {
    let mut ops = Vec::new();

    let old_index: HashMap<&K, usize> = old_keys.iter().enumerate().map(|(i, k)| (k, i)).collect();
    let new_index: HashMap<&K, usize> = new_keys.iter().enumerate().map(|(i, k)| (k, i)).collect();

    // 1. Removals: keys in old but not in new
    for key in old_keys {
        if !new_index.contains_key(key) {
            ops.push(DiffOp::Remove { key: key.clone() });
        }
    }

    // 2. Build the subsequence of old keys that survive (in their old order)
    let surviving: Vec<&K> = old_keys.iter().filter(|k| new_index.contains_key(k)).collect();

    // 3. Map surviving old keys to their new indices
    let new_positions: Vec<usize> = surviving
        .iter()
        .map(|k| new_index[k])
        .collect();

    // 4. Find LIS of new_positions to identify which items don't need to move
    let lis_indices = lis(&new_positions);
    let lis_set: std::collections::HashSet<usize> = lis_indices.into_iter().collect();

    // 5. Items NOT in the LIS need to be moved
    for (i, key) in surviving.iter().enumerate() {
        if !lis_set.contains(&i) {
            ops.push(DiffOp::Move {
                key: (*key).clone(),
                to: new_index[key],
            });
        }
    }

    // 6. Insertions: keys in new but not in old
    for (i, key) in new_keys.iter().enumerate() {
        if !old_index.contains_key(key) {
            ops.push(DiffOp::Insert {
                index: i,
                key: key.clone(),
            });
        }
    }

    ops
}

fn lis(seq: &[usize]) -> Vec<usize> {
    if seq.is_empty() {
        return Vec::new();
    }

    let n = seq.len();
    let mut tails: Vec<usize> = Vec::new(); // indices into seq
    let mut prev = vec![usize::MAX; n];

    for i in 0..n {
        let pos = tails
            .binary_search_by(|&t| seq[t].cmp(&seq[i]))
            .unwrap_or_else(|x| x);

        if pos == tails.len() {
            tails.push(i);
        } else {
            tails[pos] = i;
        }

        if pos > 0 {
            prev[i] = tails[pos - 1];
        }
    }

    let mut result = Vec::with_capacity(tails.len());
    let mut k = *tails.last().unwrap();
    for _ in 0..tails.len() {
        result.push(k);
        k = prev[k];
    }
    result.reverse();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_to_empty() {
        let ops = diff::<u32>(&[], &[]);
        assert!(ops.is_empty());
    }

    #[test]
    fn empty_to_some() {
        let ops = diff(&[], &[1, 2, 3]);
        assert_eq!(ops, vec![
            DiffOp::Insert { index: 0, key: 1 },
            DiffOp::Insert { index: 1, key: 2 },
            DiffOp::Insert { index: 2, key: 3 },
        ]);
    }

    #[test]
    fn some_to_empty() {
        let ops = diff(&[1, 2, 3], &[]);
        assert_eq!(ops, vec![
            DiffOp::Remove { key: 1 },
            DiffOp::Remove { key: 2 },
            DiffOp::Remove { key: 3 },
        ]);
    }

    #[test]
    fn no_change() {
        let ops = diff(&[1, 2, 3], &[1, 2, 3]);
        assert!(ops.is_empty(), "Identical lists should produce no ops: {ops:?}");
    }

    #[test]
    fn append_one() {
        let ops = diff(&[1, 2], &[1, 2, 3]);
        assert_eq!(ops, vec![DiffOp::Insert { index: 2, key: 3 }]);
    }

    #[test]
    fn prepend_one() {
        let ops = diff(&[2, 3], &[1, 2, 3]);
        assert_eq!(ops, vec![DiffOp::Insert { index: 0, key: 1 }]);
    }

    #[test]
    fn remove_middle() {
        let ops = diff(&[1, 2, 3], &[1, 3]);
        assert_eq!(ops, vec![DiffOp::Remove { key: 2 }]);
    }

    #[test]
    fn swap_two() {
        let ops = diff(&[1, 2], &[2, 1]);
        // LIS of new positions: old [1,2] maps to new positions [1,0]
        // LIS is [0] (just index 1 mapping to position 0), so key 1 needs to move
        assert!(
            ops.iter().any(|op| matches!(op, DiffOp::Move { .. })),
            "Swap should produce at least one Move: {ops:?}"
        );
        assert!(ops.iter().all(|op| !matches!(op, DiffOp::Insert { .. } | DiffOp::Remove { .. })),
            "Swap should not insert or remove: {ops:?}");
    }

    #[test]
    fn replace_all() {
        let ops = diff(&[1, 2, 3], &[4, 5, 6]);
        let removes: Vec<_> = ops.iter().filter(|o| matches!(o, DiffOp::Remove { .. })).collect();
        let inserts: Vec<_> = ops.iter().filter(|o| matches!(o, DiffOp::Insert { .. })).collect();
        assert_eq!(removes.len(), 3);
        assert_eq!(inserts.len(), 3);
    }

    #[test]
    fn reverse_list() {
        let ops = diff(&[1, 2, 3, 4], &[4, 3, 2, 1]);
        let moves: Vec<_> = ops.iter().filter(|o| matches!(o, DiffOp::Move { .. })).collect();
        assert!(
            !moves.is_empty(),
            "Reversing should produce moves: {ops:?}"
        );
        // No inserts or removes
        assert!(ops.iter().all(|o| !matches!(o, DiffOp::Insert { .. } | DiffOp::Remove { .. })));
    }

    #[test]
    fn mixed_insert_remove_move() {
        // old: [a, b, c, d]  new: [c, e, a]
        // Remove: b, d
        // Move: a (was before c, now after c)
        // Insert: e at index 1
        let ops = diff(
            &["a", "b", "c", "d"],
            &["c", "e", "a"],
        );
        let removes: Vec<_> = ops.iter().filter(|o| matches!(o, DiffOp::Remove { .. })).collect();
        let inserts: Vec<_> = ops.iter().filter(|o| matches!(o, DiffOp::Insert { .. })).collect();
        assert_eq!(removes.len(), 2, "Should remove b and d: {ops:?}");
        assert_eq!(inserts.len(), 1, "Should insert e: {ops:?}");
    }

    #[test]
    fn string_keys() {
        let ops = diff(
            &["alpha".to_string(), "beta".to_string()],
            &["beta".to_string(), "gamma".to_string()],
        );
        assert!(ops.iter().any(|o| matches!(o, DiffOp::Remove { key } if key == "alpha")));
        assert!(ops.iter().any(|o| matches!(o, DiffOp::Insert { key, .. } if key == "gamma")));
    }

    #[test]
    fn lis_basic() {
        assert_eq!(lis(&[0, 1, 2, 3]), vec![0, 1, 2, 3]);
        assert_eq!(lis(&[3, 2, 1, 0]).len(), 1);
        assert_eq!(lis(&[]).len(), 0);
    }
}
