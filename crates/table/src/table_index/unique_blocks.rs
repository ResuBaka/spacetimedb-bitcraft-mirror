use super::{btree_index::BTreeIndex, unique_btree_index::UniquePointIter, Index, RangedIndex};
use crate::indexes::RowPointer;
use itertools::Itertools;
use spacetimedb_sats::memory_usage::MemoryUsage;
use std::{
    collections::{btree_map, BTreeMap},
    iter::Peekable,
    ops::{Bound, RangeBounds},
    slice,
};

/// A 64-key neighborhood belongs to exactly one map. Sparse keys cost the
/// same B-tree nodes as the ordinary unique index; dense neighborhoods share
/// a bitmap and a size-class-packed array of pointers.
#[derive(Debug, Default)]
pub(super) struct UniqueBlocks {
    sparse: BTreeMap<u64, RowPointer>,
    // Keep TableIndex the same size for every other index type.
    blocks: Box<BTreeMap<u64, Block>>,
    rows: usize,
    frontier: SparseFrontier,
}

/// Mirrors commonly seed in ascending key order. Track the exact sparse
/// count in the highest block seen so far: a new or growing sparse tail
/// then needs no neighborhood search. Other blocks use an exact range check.
#[derive(Debug, Default)]
struct SparseFrontier {
    id: u64,
    count: usize,
}

// At 8 rows the block header and pointer array amortize comfortably; at 3
// rows ordinary entries are competitive. Keep the gap to avoid churn.
const PACK_AT: usize = 8;
const UNPACK_AT: usize = 3;

impl PartialEq for UniqueBlocks {
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows && self.entries().eq(other.entries())
    }
}
impl Eq for UniqueBlocks {}

#[derive(Debug)]
struct Block {
    bits: u64,
    slots: Box<[RowPointer]>,
}

impl Block {
    fn live(&self) -> &[RowPointer] {
        &self.slots[..self.bits.count_ones() as usize]
    }

    fn rank(&self, bit: u64) -> usize {
        (self.bits & (bit - 1)).count_ones() as usize
    }

    /// Round storage to small allocation classes. Capacity is at most 64.
    fn resize(&mut self, required: usize) {
        let cap = [1, 2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 28, 32, 40, 48, 56, 64]
            .into_iter()
            .find(|&n| n >= required)
            .unwrap();
        let live = self.live();
        let mut new = vec![RowPointer(0); cap].into_boxed_slice();
        new[..live.len()].copy_from_slice(live);
        self.slots = new;
    }

    fn entries(&self, block: u64) -> impl Iterator<Item = (u64, RowPointer)> + '_ {
        let mut bits = self.bits;
        self.live().iter().map(move |&ptr| {
            let key = (block << 6) | u64::from(bits.trailing_zeros());
            bits &= bits - 1;
            (key, ptr)
        })
    }
}

impl MemoryUsage for Block {
    fn heap_usage(&self) -> usize {
        self.slots.heap_usage()
    }
}
impl MemoryUsage for UniqueBlocks {
    fn heap_usage(&self) -> usize {
        self.sparse.heap_usage() + self.blocks.heap_usage()
    }
}

impl UniqueBlocks {
    fn bit(key: u64) -> u64 {
        1 << (key & 63)
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = (u64, RowPointer)> + '_ {
        // Used for conversion and conflict checks; keep conflict witnesses
        // in ascending key order even when both maps contain rows.
        self.sparse
            .iter()
            .map(|(&key, &ptr)| (key, ptr))
            .merge_by(self.blocks.iter().flat_map(|(&id, b)| b.entries(id)), |a, b| a.0 < b.0)
    }

    fn pack_if_dense(&mut self, key: u64) {
        let id = key >> 6;
        if id > self.frontier.id {
            self.frontier = SparseFrontier { id, count: 1 };
            return;
        }
        if id == self.frontier.id {
            self.frontier.count += 1;
            if self.frontier.count < PACK_AT {
                return;
            }
        } else if self.sparse.len() < PACK_AT {
            return;
        }
        let base = key & !63;
        let mut neighbors = self.sparse.range(base..=base + 63);
        if id != self.frontier.id && neighbors.clone().nth(PACK_AT - 1).is_none() {
            return;
        }
        // Before this insert the neighborhood had at most PACK_AT - 1 rows.
        // Copy the small, sorted batch before mutating the map.
        let mut keys = [0; PACK_AT];
        let mut slots = vec![RowPointer(0); PACK_AT].into_boxed_slice();
        let mut bits = 0;
        for (i, (&k, &ptr)) in neighbors.by_ref().enumerate() {
            keys[i] = k;
            slots[i] = ptr;
            bits |= Self::bit(k);
        }
        for k in keys {
            self.sparse.remove(&k);
        }
        self.blocks.insert(id, Block { bits, slots });
        if id == self.frontier.id {
            self.frontier.count = 0;
        }
    }

    pub(super) fn into_non_unique(self) -> BTreeIndex<u64> {
        let mut index = BTreeIndex::default();
        for (key, ptr) in self.entries() {
            index.insert(key, ptr).expect("non-unique insert");
        }
        index
    }

    pub(super) fn check_keys(
        &self,
        keys: impl Iterator<Item = u64>,
        ignore: impl Fn(&RowPointer) -> bool,
    ) -> Result<(), RowPointer> {
        for key in keys {
            if let Some(ptr) = self.seek_point(&key).next().filter(|p| !ignore(p)) {
                return Err(ptr);
            }
        }
        Ok(())
    }
}

impl Index for UniqueBlocks {
    type Key = u64;
    type PointIter<'a> = UniquePointIter;
    type Iter<'a> = BlockRange<'a>;
    const IS_RANGED: bool = true;
    fn clone_structure(&self) -> Self {
        Self::default()
    }
    fn num_keys(&self) -> usize {
        self.rows
    }
    fn insert(&mut self, key: u64, ptr: RowPointer) -> Result<(), RowPointer> {
        let Some(b) = self.blocks.get_mut(&(key >> 6)) else {
            match self.sparse.entry(key) {
                btree_map::Entry::Occupied(e) => return Err(*e.get()),
                btree_map::Entry::Vacant(e) => e.insert(ptr),
            };
            self.pack_if_dense(key);
            self.rows += 1;
            return Ok(());
        };
        let bit = Self::bit(key);
        let pos = b.rank(bit);
        if b.bits & bit != 0 {
            return Err(b.slots[pos]);
        }
        let n = b.live().len();
        if n == b.slots.len() {
            b.resize(n + 1);
        }
        b.slots.copy_within(pos..n, pos + 1);
        b.slots[pos] = ptr;
        b.bits |= bit;
        self.rows += 1;
        Ok(())
    }
    fn delete(&mut self, key: &u64, _: RowPointer) -> bool {
        let btree_map::Entry::Occupied(mut entry) = self.blocks.entry(key >> 6) else {
            let removed = self.sparse.remove(key).is_some();
            self.rows -= usize::from(removed);
            if removed && key >> 6 == self.frontier.id {
                self.frontier.count -= 1;
            }
            return removed;
        };
        let b = entry.get_mut();
        let bit = Self::bit(*key);
        if b.bits & bit == 0 {
            return false;
        }
        let n = b.live().len();
        let pos = b.rank(bit);
        b.slots.copy_within(pos + 1..n, pos);
        b.bits &= !bit;
        if n - 1 <= UNPACK_AT {
            let (id, b) = entry.remove_entry();
            self.sparse.extend(b.entries(id));
            if id == self.frontier.id {
                self.frontier.count = n - 1;
            }
        } else if n - 1 <= b.slots.len() / 2 {
            b.resize(n - 1);
        }
        self.rows -= 1;
        true
    }
    fn clear(&mut self) {
        self.blocks.clear();
        self.sparse.clear();
        self.rows = 0;
        self.frontier = SparseFrontier::default();
    }
    fn seek_point(&self, key: &u64) -> UniquePointIter {
        let bit = Self::bit(*key);
        UniquePointIter::new(match self.blocks.get(&(key >> 6)) {
            Some(b) => (b.bits & bit != 0).then(|| b.slots[b.rank(bit)]),
            None => self.sparse.get(key).copied(),
        })
    }
    fn iter(&self) -> BlockRange<'_> {
        self.seek_range(&(..))
    }
    fn can_merge(&self, other: &Self, ignore: impl Fn(&RowPointer) -> bool) -> Result<(), RowPointer> {
        self.check_keys(other.entries().map(|(k, _)| k), ignore)
    }
}

#[derive(Clone)]
pub(super) enum BlockRange<'a> {
    Sparse(btree_map::Range<'a, u64, RowPointer>),
    Mixed(Box<MixedRange<'a>>),
    Packed(PackedRange<'a>),
}

#[derive(Clone)]
pub(super) struct MixedRange<'a> {
    sparse: Peekable<btree_map::Range<'a, u64, RowPointer>>,
    packed: PackedRange<'a>,
}

#[derive(Clone)]
pub(super) struct PackedRange<'a> {
    blocks: Peekable<btree_map::Range<'a, u64, Block>>,
    rows: slice::Iter<'a, RowPointer>,
    low: u64,
    high: u64,
}

impl Iterator for BlockRange<'_> {
    type Item = RowPointer;
    fn next(&mut self) -> Option<RowPointer> {
        match self {
            Self::Sparse(rows) => rows.next().map(|(_, &ptr)| ptr),
            Self::Packed(packed) => packed.next(),
            Self::Mixed(mixed) => loop {
                if let Some(ptr) = mixed.packed.rows.next() {
                    return Some(*ptr);
                }
                if let Some(&(&key, _)) = mixed.sparse.peek()
                    && mixed.packed.blocks.peek().is_none_or(|&(&id, _)| key >> 6 < id)
                {
                    return mixed.sparse.next().map(|(_, &ptr)| ptr);
                }
                mixed.packed.load_block()?;
            },
        }
    }
}

impl PackedRange<'_> {
    fn load_block(&mut self) -> Option<()> {
        let (&id, b) = self.blocks.next()?;
        let start = if id == self.low >> 6 {
            b.rank(UniqueBlocks::bit(self.low))
        } else {
            0
        };
        let end = if id == self.high >> 6 {
            (b.bits & (u64::MAX >> (63 - (self.high & 63)))).count_ones() as usize
        } else {
            b.live().len()
        };
        self.rows = b.slots[start..end].iter();
        Some(())
    }

    fn next(&mut self) -> Option<RowPointer> {
        loop {
            if let Some(ptr) = self.rows.next() {
                return Some(*ptr);
            }
            self.load_block()?;
        }
    }
}
impl RangedIndex for UniqueBlocks {
    type RangeIter<'a> = BlockRange<'a>;
    fn seek_range(&self, range: &impl RangeBounds<u64>) -> BlockRange<'_> {
        use Bound::*;
        let low = match range.start_bound() {
            Included(&k) => Some(k),
            Excluded(&k) => k.checked_add(1),
            Unbounded => Some(0),
        };
        let high = match range.end_bound() {
            Included(&k) => Some(k),
            Excluded(&k) => k.checked_sub(1),
            Unbounded => Some(u64::MAX),
        };
        let (Some(low), Some(high)) = (low, high) else {
            return BlockRange::Sparse(Default::default());
        };
        if low > high {
            return BlockRange::Sparse(Default::default());
        }
        let sparse = self.sparse.range(low..=high);
        let mut blocks = self.blocks.range((low >> 6)..=(high >> 6)).peekable();
        if blocks.peek().is_none() {
            return BlockRange::Sparse(sparse);
        }
        let packed = PackedRange {
            blocks,
            rows: [].iter(),
            low,
            high,
        };
        let mut sparse = sparse.peekable();
        if sparse.peek().is_none() {
            return BlockRange::Packed(packed);
        }
        BlockRange::Mixed(Box::new(MixedRange { sparse, packed }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table_index::{IndexKind, TableIndex, TypedIndex, TypedIndexKey};
    use spacetimedb_sats::{AlgebraicType, ProductType};
    use std::ops::Bound::{Excluded, Included, Unbounded};

    #[test]
    fn sparse_population_uses_ordinary_nodes_and_only_dense_neighborhoods_migrate() {
        let mut idx = UniqueBlocks::default();
        let mut oracle = BTreeMap::new();
        for key in (0..65536).step_by(64).chain([u64::MAX]) {
            let ptr = RowPointer(!key);
            idx.insert(key, ptr).unwrap();
            oracle.insert(key, ptr);
        }
        assert!(idx.blocks.is_empty());
        assert_eq!(idx.sparse, oracle);
        for key in (65..=71).rev() {
            idx.insert(key, RowPointer(!key)).unwrap();
            oracle.insert(key, RowPointer(!key));
        }
        assert_eq!(idx.blocks.len(), 1);
        assert_eq!(idx.blocks[&1].live().len(), PACK_AT);
        assert!(idx.sparse.range(64..128).next().is_none());
        for k in 68..=71 {
            assert!(idx.delete(&k, RowPointer(0)));
            oracle.remove(&k);
        }
        assert_eq!(idx.blocks[&1].live().len(), 4);
        // The same logical rows reached by a different history stay sparse.
        let mut sparse_only = UniqueBlocks::default();
        for (&k, &ptr) in &oracle {
            sparse_only.insert(k, ptr).unwrap();
        }
        assert_eq!(idx, sparse_only);
        for (start, end) in [(0, 256), (65, 66), (69, 400), (13, 64), (7, u64::MAX)] {
            let range = idx.seek_range(&(start..=end));
            assert!(range.clone().eq(oracle.range(start..=end).map(|(_, &v)| v)));
        }
        assert_eq!(idx.insert(66, RowPointer(9)), Err(RowPointer(!66)));
        assert!(idx.delete(&64, RowPointer(0)));
        oracle.remove(&64);
        assert!(idx.blocks.is_empty());
        assert_eq!(idx.sparse, oracle);
        // Four resident keys do not cause repeated pack/unpack at the boundary.
        idx.insert(64, RowPointer(42)).unwrap();
        assert!(idx.blocks.is_empty());
        idx.clear();
        assert!(idx.iter().next().is_none());
        assert_eq!(idx.num_key_bytes(), 0);
    }

    #[test]
    fn ordered_queries_match_btree_through_repeated_density_changes() {
        let mut idx = UniqueBlocks::default();
        let mut oracle = BTreeMap::new();
        let mut rnd = 3u64;
        for step in 0..12000 {
            rnd = rnd.wrapping_mul(6364136223846793005).wrapping_add(1);
            let offset = rnd >> 48;
            let key = if rnd & 4 == 0 {
                offset << 14
            } else {
                u64::MAX - offset % 256
            };
            if (step / 1024) % 2 == 0 {
                let ptr = RowPointer(rnd);
                let expected = match oracle.entry(key) {
                    btree_map::Entry::Occupied(e) => Err(*e.get()),
                    btree_map::Entry::Vacant(e) => {
                        e.insert(ptr);
                        Ok(())
                    }
                };
                assert_eq!(idx.insert(key, ptr), expected);
            } else {
                assert_eq!(idx.delete(&key, RowPointer(0)), oracle.remove(&key).is_some());
            }
            assert_eq!(idx.seek_point(&key).next(), oracle.get(&key).copied());
            if step % 64 == 0 {
                assert_eq!(idx.num_keys(), oracle.len());
                assert!(idx.iter().eq(oracle.values().copied()));
                let bounds = (Excluded(key.saturating_sub(101)), Included(key));
                assert!(idx.seek_range(&bounds).eq(oracle.range(bounds).map(|(_, &v)| v)));
            }
        }
    }

    #[test]
    fn highest_block_count_survives_unpack_delete_repack_and_clear() {
        let mut idx = UniqueBlocks::default();
        for base in [u64::MAX & !63, 0] {
            for off in (0..8).rev() {
                idx.insert(base + off, RowPointer(off)).unwrap();
            }
            for off in 3..8 {
                assert!(idx.delete(&(base + off), RowPointer(0)));
            }
            assert_eq!(idx.frontier.count, 3);
            assert!(idx.delete(&base, RowPointer(0)));
            assert!(!idx.delete(&base, RowPointer(0)));
            assert!(idx.insert(base + 1, RowPointer(0)).is_err());
            for off in 3..9 {
                idx.insert(base + off, RowPointer(off)).unwrap();
            }
            assert_eq!(idx.blocks[&(base >> 6)].live().len(), PACK_AT);
            assert!(idx.sparse.is_empty());
            idx.clear();
        }
    }

    #[test]
    fn block_ranges_and_accounting_follow_logical_keys() {
        let mut idx = UniqueBlocks::default();
        let mut oracle = BTreeMap::new();
        let keys = (0..130).rev().chain([1 << 63, u64::MAX - 1, u64::MAX]);
        for k in keys {
            let ptr = RowPointer(k.rotate_left(17));
            idx.insert(k, ptr).unwrap();
            assert_eq!(idx.insert(k, RowPointer(!ptr.0)), Err(ptr));
            oracle.insert(k, ptr);
        }
        for k in (0..130).step_by(3) {
            assert!(idx.delete(&k, RowPointer(0)));
            assert!(!idx.delete(&k, RowPointer(0)));
            oracle.remove(&k);
        }
        assert_eq!(idx.num_rows(), oracle.len());
        assert_eq!(idx.num_key_bytes(), (oracle.len() * 8) as u64);
        for k in [0, 1, 62, 63, 64, 65, 127, 129, 1 << 63, u64::MAX - 1, u64::MAX] {
            assert_eq!(idx.seek_point(&k).next(), oracle.get(&k).copied());
            for start in [Unbounded, Included(k), Excluded(k)] {
                for end in [Unbounded, Included(k), Excluded(k), Included(u64::MAX)] {
                    if start == Excluded(k) && end == Excluded(k) {
                        continue;
                    }
                    let mut found = idx.seek_range(&(start, end));
                    let mut expected = oracle.range((start, end)).map(|(_, v)| *v);
                    assert_eq!(found.next(), expected.next());
                    assert!(found.clone().eq(expected.clone()));
                    assert!(found.eq(expected));
                }
            }
        }
        for (k, _) in oracle {
            assert!(idx.delete(&k, RowPointer(0)));
        }
        assert!(idx.blocks.is_empty());
        idx.insert(u64::MAX, RowPointer(0)).unwrap();
        idx.clear();
        assert_eq!(idx.num_key_bytes(), 0);
    }

    #[test]
    fn mixed_storage_conflicts_staging_and_conversions() {
        let ty = ProductType::from([AlgebraicType::U64]);
        let mut committed = TableIndex::new(&ty, [0].into(), IndexKind::BTree, true).unwrap();
        assert!(committed.use_blocks_if_empty());
        let mut tx = committed.clone_structure();
        assert!(matches!(tx.idx, TypedIndex::UniqueBTreeU64(_)));
        let k = TypedIndexKey::U64(u64::MAX);
        committed.idx.insert(k.clone(), RowPointer(0)).unwrap();
        tx.idx.insert(k.clone(), RowPointer(8)).unwrap();
        assert!(!tx.use_blocks_if_empty());
        assert_eq!(committed.can_merge(&tx, |_| false), Err(RowPointer(0)));
        assert_eq!(committed.can_merge(&tx, |p| p.0 == 0), Ok(()));
        assert_eq!(tx.can_merge(&committed, |_| false), Err(RowPointer(8)));
        assert_eq!(committed.can_merge(&committed, |_| false), Err(RowPointer(0)));
        committed.make_non_unique();
        assert!(!committed.is_unique());
        committed.idx.insert(k.clone(), RowPointer(9)).unwrap();
        assert!(committed.make_unique().is_err());
        assert_eq!(committed.num_key_bytes(), 16);
        assert!(committed.idx.delete(&k, RowPointer(9)));
        committed.make_unique().unwrap();
        assert_eq!(committed.iter().collect::<Vec<_>>(), [RowPointer(0)]);
        assert_eq!(committed.num_key_bytes(), 8);
        assert!(!committed.use_blocks_if_empty());
    }
}
