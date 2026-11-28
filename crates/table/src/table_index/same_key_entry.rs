use crate::{indexes::RowPointer, static_assert_size};
use core::slice;
use spacetimedb_data_structures::map::{hash_set, HashCollectionExt, HashSet};
use spacetimedb_memory_usage::MemoryUsage;

/// A supporting type for multimap implementations
/// that handles all the values for the same key,
/// leaving the multimap to only have to care about the keys.
///
/// Keep one or two pointers in the map itself. The larger collections only
/// allocate for keys that need them; boxing the hash set keeps it from
/// determining the size of every entry.
#[derive(Debug, Default, Eq)]
pub enum SameKeyEntry {
    #[default]
    Empty,
    One(RowPointer),
    Two([RowPointer; 2]),
    List(Vec<RowPointer>),
    Large(Box<HashSet<RowPointer>>),
}

static_assert_size!(SameKeyEntry, 24);

impl PartialEq for SameKeyEntry {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Large(a), Self::Large(b)) => a == b,
            (Self::Large(_), _) | (_, Self::Large(_)) => false,
            // Spilled lists keep their capacity on deletion. Their contents
            // compare like the original inline list, regardless of capacity.
            _ => self.iter().eq(other.iter()),
        }
    }
}

impl MemoryUsage for SameKeyEntry {
    fn heap_usage(&self) -> usize {
        match self {
            Self::Empty | Self::One(_) | Self::Two(_) => 0,
            Self::List(x) => x.heap_usage(),
            Self::Large(x) => x.heap_usage(),
        }
    }
}

impl SameKeyEntry {
    /// The number of elements
    /// beyond which the strategy is changed from small to large storage.
    const LARGE_AFTER_LEN: usize = 4096 / size_of::<RowPointer>();

    /// Pushes `val` as an entry for the key.
    ///
    /// This assumes that `val` was previously not recorded.
    /// The structure does not check whether it was previously resident.
    /// As a consequence, the time complexity is `O(k)` amortized.
    pub(super) fn push(&mut self, val: RowPointer) {
        match self {
            Self::Empty => *self = Self::One(val),
            Self::One(first) => *self = Self::Two([*first, val]),
            Self::Two(pair) => {
                let mut list = Vec::with_capacity(4);
                list.extend_from_slice(pair);
                list.push(val);
                *self = Self::List(list);
            }
            Self::List(list) if list.len() <= Self::LARGE_AFTER_LEN => {
                list.push(val);
            }
            Self::List(list) => {
                // Reconstruct into a set.
                let mut set = HashSet::with_capacity(list.len() + 1);
                set.extend(list.drain(..));

                // Add `val`.
                set.insert(val);

                *self = Self::Large(Box::new(set));
            }
            Self::Large(set) => {
                set.insert(val);
            }
        }
    }

    /// Deletes `val` as an entry for the key.
    ///
    /// Returns `(was_deleted, is_empty)`.
    pub(super) fn delete(&mut self, val: RowPointer) -> (bool, bool) {
        match self {
            Self::Empty => (false, true),
            Self::One(ptr) if *ptr == val => {
                *self = Self::Empty;
                (true, true)
            }
            Self::One(_) => (false, false),
            Self::Two([a, b]) => {
                let remaining = if *a == val {
                    *b
                } else if *b == val {
                    *a
                } else {
                    return (false, false);
                };
                *self = Self::One(remaining);
                (true, false)
            }
            Self::List(list) => {
                // The `list` is not sorted, so we have to do a linear scan first.
                if let Some(idx) = list.iter().position(|v| *v == val) {
                    list.swap_remove(idx);
                    (true, list.is_empty())
                } else {
                    (false, false)
                }
            }
            Self::Large(set) => {
                let removed = set.remove(&val);
                let empty = set.is_empty();
                (removed, empty)
            }
        }
    }

    /// Returns the number of entries for this key.
    pub(super) fn count(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::One(_) => 1,
            Self::Two(_) => 2,
            Self::List(list) => list.len(),
            Self::Large(set) => set.len(),
        }
    }

    /// Returns an iterator over all the entries for this key.
    pub(super) fn iter(&self) -> SameKeyEntryIter<'_> {
        match self {
            Self::Empty => Self::empty_iter(),
            Self::One(ptr) => SameKeyEntryIter::Small(slice::from_ref(ptr).iter()),
            Self::Two(pair) => SameKeyEntryIter::Small(pair.iter()),
            Self::List(list) => SameKeyEntryIter::Small(list.iter()),
            Self::Large(set) => SameKeyEntryIter::Large(set.iter().into()),
        }
    }

    /// Returns an iterator over no entries.
    pub(super) fn empty_iter<'a>() -> SameKeyEntryIter<'a> {
        SameKeyEntryIter::Small(const { &[] }.iter())
    }
}

/// Returns an iterator for a key's entries `ske`.
/// This efficiently handles the case where there's no key (`None`).
pub(super) fn same_key_iter(ske: Option<&SameKeyEntry>) -> SameKeyEntryIter<'_> {
    match ske {
        None => SameKeyEntry::empty_iter(),
        Some(ske) => ske.iter(),
    }
}

/// An iterator over values in a [`SameKeyEntry`].
#[derive(Clone)]
pub enum SameKeyEntryIter<'a> {
    Small(slice::Iter<'a, RowPointer>),
    /// This variant doesn't occur so much
    /// and we'd like to reduce the footprint of `SameKeyEntryIter`.
    Large(Box<hash_set::Iter<'a, RowPointer>>),
}

static_assert_size!(SameKeyEntryIter, 16);

impl Iterator for SameKeyEntryIter<'_> {
    type Item = RowPointer;

    fn count(self) -> usize {
        match self {
            Self::Small(list) => list.len(),
            Self::Large(set) => set.len(),
        }
    }

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Small(list) => list.next(),
            Self::Large(set) => set.next(),
        }
        .copied()
    }
}

/// An iterator over many [`SameKeyEntry`]s.
#[derive(Clone)]
pub struct ManySameKeyEntryIter<'a, OuterIter> {
    /// The outer iterator providing [`SameKeyEntry`]s.
    outer: OuterIter,
    /// The inner iterator for the value set for a found key.
    inner: SameKeyEntryIter<'a>,
}

impl<OuterIter> ManySameKeyEntryIter<'_, OuterIter> {
    /// Returns an iterator drawing entries from `outer`.
    pub fn new(outer: OuterIter) -> Self {
        let inner = SameKeyEntry::empty_iter();
        Self { outer, inner }
    }
}

impl<'a, OI: Iterator<Item = &'a SameKeyEntry>> Iterator for ManySameKeyEntryIter<'a, OI> {
    type Item = RowPointer;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // While the inner iterator has elements, yield them.
            if let Some(val) = self.inner.next() {
                return Some(val);
            }
            // Advance and get a new inner, if possible, or quit.
            // We'll come back and yield elements from it in the next iteration.
            let inner = self.outer.next()?;
            self.inner = inner.iter();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_entries_delete_either_pointer_without_allocating() {
        let first = RowPointer(0);
        let second = RowPointer(u64::MAX);
        for (remove, keep) in [(first, second), (second, first)] {
            let mut entry = SameKeyEntry::default();
            entry.push(first);
            entry.push(second);
            assert_eq!(entry.heap_usage(), 0);
            assert_eq!(entry.iter().collect::<Vec<_>>(), [first, second]);
            assert_eq!(entry.delete(RowPointer(7)), (false, false));
            assert_eq!(entry.delete(remove), (true, false));
            assert_eq!(entry.delete(remove), (false, false));
            assert_eq!(entry.iter().collect::<Vec<_>>(), [keep]);
            assert_eq!(entry.delete(keep), (true, true));
            assert_eq!(entry.count(), 0);
            assert_eq!(entry.iter().next(), None);
        }
    }

    #[test]
    fn spilled_entries_preserve_all_pointers() {
        // Exercise both the first overflow and the list-to-set conversion.
        for len in [3, SameKeyEntry::LARGE_AFTER_LEN + 1, SameKeyEntry::LARGE_AFTER_LEN + 2] {
            let mut entry = SameKeyEntry::default();
            let expected: Vec<_> = (0..len as u64).map(RowPointer).collect();
            for &ptr in &expected {
                entry.push(ptr);
            }
            assert!(entry.heap_usage() > 0);
            let mut found: Vec<_> = entry.iter().collect();
            found.sort_unstable();
            assert_eq!(found, expected);
            // Remove in insertion order so list deletion moves its last item.
            for (i, ptr) in expected.into_iter().enumerate() {
                assert_eq!(entry.delete(ptr), (true, i + 1 == len));
                assert_eq!(entry.count(), len - i - 1);
            }
        }
    }

    #[test]
    fn shrinking_a_list_preserves_inline_equality_and_reuses_capacity() {
        let mut pair = SameKeyEntry::default();
        let mut spilled = SameKeyEntry::default();
        for ptr in [RowPointer(1), RowPointer(2)] {
            pair.push(ptr);
            spilled.push(ptr);
        }
        spilled.push(RowPointer(3));
        let capacity_bytes = spilled.heap_usage();
        assert_eq!(spilled.delete(RowPointer(3)), (true, false));
        assert_eq!(spilled, pair);
        assert_eq!(spilled.heap_usage(), capacity_bytes);
        spilled.push(RowPointer(4));
        assert_eq!(spilled.heap_usage(), capacity_bytes);
    }
}
