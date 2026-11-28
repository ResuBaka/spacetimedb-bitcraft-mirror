use super::{TableStats, TxMetrics};
use crate::db_metrics::DB_METRICS;
use crate::execution_context::WorkloadType;
use crate::traits::TxDataTableEntry;
use parking_lot::Mutex;
use prometheus::{Histogram, IntCounter, IntGauge};
use spacetimedb_data_structures::map::DefaultHashBuilder;
use spacetimedb_lib::Identity;
use spacetimedb_primitives::TableId;
use spacetimedb_schema::table_name::TableName;
use std::{cell::RefCell, hash::BuildHasher};

struct TransactionHandles {
    db: Identity,
    workload: WorkloadType,
    reducer: Box<str>,
    committed: bool,
    count: IntCounter,
    cpu: Histogram,
    elapsed: Histogram,
}

thread_local! {
    // Transaction series are never removed. Keep only the last label set per thread.
    static LAST_TX: RefCell<Option<TransactionHandles>> = const { RefCell::new(None) };
}

pub(super) fn record_transaction(tx: &TxMetrics, reducer: &str) {
    LAST_TX.with_borrow_mut(|slot| {
        if slot.as_ref().is_none_or(|h| {
            h.db != tx.database_identity
                || h.workload != tx.workload
                || h.reducer.as_ref() != reducer
                || h.committed != tx.committed
        }) {
            let db = &tx.database_identity;
            let workload = &tx.workload;
            *slot = Some(TransactionHandles {
                db: *db,
                workload: *workload,
                reducer: reducer.into(),
                committed: tx.committed,
                count: DB_METRICS
                    .rdb_num_txns
                    .with_label_values(workload, db, reducer, &tx.committed),
                cpu: DB_METRICS.rdb_txn_cpu_time_sec.with_label_values(workload, db, reducer),
                elapsed: DB_METRICS
                    .rdb_txn_elapsed_time_sec
                    .with_label_values(workload, db, reducer),
            });
        }
        let h = slot.as_ref().unwrap();
        h.count.inc();
        h.cpu.observe((tx.elapsed_time - tx.lock_wait_time).as_secs_f64());
        h.elapsed.observe(tx.elapsed_time.as_secs_f64());
    });
}

struct TableHandles {
    db: Identity,
    id: TableId,
    name: TableName,
    workload: WorkloadType,
    reducer: Box<str>,
    rows: IntGauge,
    bytes: IntGauge,
    inserts: IntCounter,
    deletes: IntCounter,
    index_counters: Option<(IntCounter, IntCounter)>,
}

// Bounded independently of the number of databases, reducers, and tables ever seen.
// Use the same slot for all label sets of a table so removal is serialized with
// lookup and update, even for two recorders reporting the same database.
static TABLES: [Mutex<Option<TableHandles>>; 1024] = [const { Mutex::new(None) }; 1024];

pub(super) fn record_table(
    db: &Identity,
    workload: &WorkloadType,
    reducer: &str,
    id: TableId,
    entry: &TxDataTableEntry,
    stats: Option<&TableStats>,
) {
    let offset = DefaultHashBuilder::default().hash_one(db) as usize;
    let mut slot = TABLES[offset.wrapping_add(id.0 as usize) % TABLES.len()].lock();
    let name = &entry.table_name;
    let Some(stats) = stats else {
        *slot = None;
        let _ = DB_METRICS.rdb_num_table_rows.remove_label_values(db, &id.0, name);
        let _ = DB_METRICS.rdb_table_size.remove_label_values(db, &id.0, name);
        let _ = DB_METRICS
            .rdb_num_rows_inserted
            .remove_label_values(workload, db, reducer, &id.0, name);
        let _ = DB_METRICS
            .rdb_num_rows_deleted
            .remove_label_values(workload, db, reducer, &id.0, name);
        let _ = DB_METRICS
            .rdb_num_index_entries_inserted
            .remove_label_values(workload, db, reducer, &id.0, name);
        let _ = DB_METRICS
            .rdb_num_index_entries_deleted
            .remove_label_values(workload, db, reducer, &id.0, name);
        return;
    };

    if slot.as_ref().is_none_or(|h| {
        h.db != *db || h.id != id || h.name != *name || h.workload != *workload || h.reducer.as_ref() != reducer
    }) {
        *slot = Some(TableHandles {
            db: *db,
            id,
            name: name.clone(),
            workload: *workload,
            reducer: reducer.into(),
            rows: DB_METRICS.rdb_num_table_rows.with_label_values(db, &id.0, name),
            bytes: DB_METRICS.rdb_table_size.with_label_values(db, &id.0, name),
            inserts: DB_METRICS
                .rdb_num_rows_inserted
                .with_label_values(workload, db, reducer, &id.0, name),
            deletes: DB_METRICS
                .rdb_num_rows_deleted
                .with_label_values(workload, db, reducer, &id.0, name),
            index_counters: None,
        });
    }
    let h = slot.as_mut().unwrap();
    h.rows.set(stats.row_count as i64);
    h.bytes.set(stats.bytes_occupied_overestimate as i64);
    let inserts = entry.inserts.len() as u64;
    let deletes = entry.deletes.len() as u64;
    h.inserts.inc_by(inserts);
    h.deletes.inc_by(deletes);
    if stats.num_indices > 0 {
        // Create these series only once there is an index, even on a cache hit.
        let (index_inserts, index_deletes) = h.index_counters.get_or_insert_with(|| {
            (
                DB_METRICS
                    .rdb_num_index_entries_inserted
                    .with_label_values(workload, db, reducer, &id.0, name),
                DB_METRICS
                    .rdb_num_index_entries_deleted
                    .with_label_values(workload, db, reducer, &id.0, name),
            )
        });
        index_inserts.inc_by(inserts * stats.num_indices as u64);
        index_deletes.inc_by(deletes * stats.num_indices as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn transaction_handles_follow_labels_and_commit_outcome() {
        let db = Identity::from_byte_array([0x93; 32]);
        let mut tx = TxMetrics {
            table_stats: Default::default(),
            workload: WorkloadType::Reducer,
            database_identity: db,
            elapsed_time: Duration::from_secs(3),
            lock_wait_time: Duration::from_secs(1),
            committed: true,
            exec_metrics: Default::default(),
        };
        for (reducer, committed) in [("a", true), ("a", true), ("a", false), ("b", true)] {
            tx.committed = committed;
            record_transaction(&tx, reducer);
        }
        for (reducer, committed, count) in [("a", true, 2), ("a", false, 1), ("b", true, 1)] {
            assert_eq!(
                DB_METRICS
                    .rdb_num_txns
                    .with_label_values(&tx.workload, &db, reducer, &committed)
                    .get(),
                count
            );
        }
        assert_eq!(
            DB_METRICS
                .rdb_txn_cpu_time_sec
                .with_label_values(&tx.workload, &db, "a")
                .get_sample_sum(),
            6.0
        );
        assert_eq!(
            DB_METRICS
                .rdb_txn_elapsed_time_sec
                .with_label_values(&tx.workload, &db, "a")
                .get_sample_sum(),
            9.0
        );
    }

    #[test]
    fn table_handles_follow_drop_recreation_and_label_changes() {
        let db = Identity::from_byte_array([0x94; 32]);
        let id = TableId(71);
        let name = TableName::for_test("cache_lifecycle");
        let mut entry = TxDataTableEntry::new(name.clone());
        entry.inserts = [spacetimedb_sats::product!()].into();
        let mut stats = TableStats {
            row_count: 17,
            bytes_occupied_overestimate: 128,
            num_indices: 0,
        };
        let workload = &WorkloadType::Reducer;
        let report = |reducer, stats: &TableStats| record_table(&db, workload, reducer, id, &entry, Some(stats));
        report("first", &stats);
        assert!(DB_METRICS
            .rdb_num_index_entries_inserted
            .remove_label_values(workload, &db, "first", &id.0, &name)
            .is_err());
        stats.num_indices = 3;
        report("first", &stats);
        report("second", &stats);
        report("first", &stats);
        let inserts = |r: &str| {
            DB_METRICS
                .rdb_num_rows_inserted
                .with_label_values(workload, &db, r, &id.0, &name)
        };
        let before_drop = inserts("first");
        assert_eq!(before_drop.get(), 3);
        assert_eq!(inserts("second").get(), 1);
        assert_eq!(
            DB_METRICS
                .rdb_num_index_entries_inserted
                .with_label_values(workload, &db, "first", &id.0, &name)
                .get(),
            6
        );

        let old_gauge = DB_METRICS.rdb_num_table_rows.with_label_values(&db, &id.0, &name);
        record_table(&db, workload, "first", id, &entry, None);
        stats.row_count = 4;
        report("first", &stats);
        assert_eq!(before_drop.get(), 3);
        assert_eq!(inserts("first").get(), 1);
        assert_eq!(old_gauge.get(), 17);
        assert_eq!(
            DB_METRICS.rdb_num_table_rows.with_label_values(&db, &id.0, &name).get(),
            4
        );
    }
}
