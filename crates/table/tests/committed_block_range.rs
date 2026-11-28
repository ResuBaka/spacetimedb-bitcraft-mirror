use spacetimedb_primitives::IndexId;
use spacetimedb_sats::{bsatn::to_vec, product, AlgebraicType, AlgebraicValue, ProductType, ProductValue};
use spacetimedb_schema::schema::TableSchema;
use spacetimedb_table::{
    blob_store::HashMapBlobStore,
    indexes::SquashedOffset,
    page_pool::PagePool,
    table::Table,
    table_index::{IndexKind, PointOrRange, TableIndex},
};
use std::ops::Bound::{Excluded, Included};

#[test]
fn committed_index_bsatn_range_yields_real_rows_after_update() {
    let ty = ProductType::from([AlgebraicType::U64, AlgebraicType::U64]);
    let schema = TableSchema::from_product_type(ty.clone());
    let mut table = Table::new(schema.into(), SquashedOffset::COMMITTED_STATE);
    let pool = PagePool::new_for_test();
    let mut blobs = HashMapBlobStore::default();
    let id = IndexId(1);
    let mut index = TableIndex::new(&ty, [0].into(), IndexKind::BTree, true).unwrap();
    assert!(index.use_blocks_if_empty());
    // SAFETY: index was built from this table's actual row type.
    unsafe { table.insert_index(&blobs, id, index) }.unwrap();
    let base = u64::MAX - 191;
    for offset in (0..=191).rev() {
        table
            .insert(&pool, &mut blobs, &product![base + offset, offset])
            .unwrap();
    }
    let probe = |table: &Table| {
        let index = &table.indexes[&id];
        let encoded = to_vec(&(base + 65)).unwrap();
        index
            .seek_point(&index.key_from_bsatn(&encoded).unwrap())
            .next()
            .unwrap()
    };
    let ptr = probe(&table);
    assert_eq!(
        table.delete(&mut blobs, ptr, |r| r.to_product_value()),
        Some(product![base + 65, 65u64])
    );
    table.insert(&pool, &mut blobs, &product![base + 65, 987u64]).unwrap();
    let index = &table.indexes[&id];
    let prefix = ProductValue::from(Vec::<AlgebraicValue>::new());
    let low = Excluded(AlgebraicValue::U64(base + 58));
    let high = Included(AlgebraicValue::U64(base + 132));
    let encoded_prefix = to_vec(&prefix).unwrap();
    let encoded_low = to_vec(&low).unwrap();
    let encoded_high = to_vec(&high).unwrap();
    let bsatn = index
        .bounds_from_bsatn(&encoded_prefix, 0u16.into(), &encoded_low, &encoded_high)
        .unwrap();
    let bounds = (low, high);
    let alg = index.bounds_from_algbraic_value(&prefix, &bounds).unwrap();
    assert_eq!(bsatn, alg);
    let PointOrRange::Range(start, end) = alg else {
        panic!("expected a range")
    };
    let result = index
        .seek_range(&(start, end))
        .unwrap()
        .map(|ptr| table.get_row_ref(&blobs, ptr).unwrap().to_product_value());
    assert!(result.eq((59..=132).map(|k| product![base + k, if k == 65 { 987u64 } else { k }])));
    assert_eq!(index.num_key_bytes(), 192 * 8);
}
