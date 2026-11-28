use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use prometheus::{IntCounter, IntCounterVec, IntGauge, Opts};
use spacetimedb_datastore::{db_metrics::DbMetrics, execution_context::WorkloadType};
use spacetimedb_lib::Identity;
use spacetimedb_metrics::typed_prometheus::AsPrometheusLabel;
use std::{collections::HashMap, hint::black_box};

const REDUCER: &str = "update_entity";
const WORKLOAD: WorkloadType = WorkloadType::Reducer;

struct Table {
    id: u32,
    id_label: String,
    name: String,
}

// The two gauges and four counters updated by TxMetrics::report for an indexed table.
struct TableMetrics {
    rows: IntGauge,
    bytes: IntGauge,
    inserts: IntCounter,
    index_inserts: IntCounter,
    deletes: IntCounter,
    index_deletes: IntCounter,
}

impl TableMetrics {
    fn resolve(metrics: &DbMetrics, db: &Identity, table: &Table) -> Self {
        let id = &table.id;
        let name = table.name.as_str();
        Self {
            rows: metrics.rdb_num_table_rows.with_label_values(db, id, name),
            bytes: metrics.rdb_table_size.with_label_values(db, id, name),
            inserts: metrics
                .rdb_num_rows_inserted
                .with_label_values(&WORKLOAD, db, REDUCER, id, name),
            index_inserts: metrics
                .rdb_num_index_entries_inserted
                .with_label_values(&WORKLOAD, db, REDUCER, id, name),
            deletes: metrics
                .rdb_num_rows_deleted
                .with_label_values(&WORKLOAD, db, REDUCER, id, name),
            index_deletes: metrics
                .rdb_num_index_entries_deleted
                .with_label_values(&WORKLOAD, db, REDUCER, id, name),
        }
    }

    fn record(&self) {
        self.rows.set(10_000);
        self.bytes.set(65_536);
        self.inserts.inc_by(1);
        self.index_inserts.inc_by(2);
        self.deletes.inc_by(1);
        self.index_deletes.inc_by(2);
    }
}

fn transaction_metrics(c: &mut Criterion, db: &Identity, metrics: &DbMetrics) {
    let resolve = |db: &Identity| {
        (
            metrics.rdb_num_txns.with_label_values(&WORKLOAD, db, REDUCER, &true),
            metrics.rdb_txn_cpu_time_sec.with_label_values(&WORKLOAD, db, REDUCER),
            metrics
                .rdb_txn_elapsed_time_sec
                .with_label_values(&WORKLOAD, db, REDUCER),
        )
    };
    let handles = resolve(db);
    let record = |(count, cpu, elapsed): &(IntCounter, prometheus::Histogram, prometheus::Histogram)| {
        count.inc();
        cpu.observe(0.0001);
        elapsed.observe(0.0002);
    };
    let mut group = c.benchmark_group("prometheus/transaction");
    group.bench_function("typed_lookup", |b| b.iter(|| record(&resolve(black_box(db)))));
    group.bench_function("cached_handles", |b| b.iter(|| record(black_box(&handles))));
}

fn table_metrics(c: &mut Criterion, db: &Identity, metrics: &DbMetrics, count: usize) {
    let tables: Vec<_> = (0..count)
        .map(|i| {
            let id = 4096 + 3 * i as u32;
            Table {
                id,
                id_label: id.to_string(),
                name: format!("entity_state_{i}"),
            }
        })
        .collect();
    // Use sparse IDs: compare an actual keyed cache lookup with the upper bound
    // from having handles attached directly to the table's reporting context.
    let handles: Vec<_> = tables.iter().map(|t| TableMetrics::resolve(metrics, db, t)).collect();
    let by_id: HashMap<_, _> = tables
        .iter()
        .map(|t| (t.id, TableMetrics::resolve(metrics, db, t)))
        .collect();
    let mut cursor = (0..count).cycle();
    let mut next = || black_box(cursor.next().unwrap());
    let mut group = c.benchmark_group("prometheus/indexed_table");
    group.bench_function(BenchmarkId::new("typed_lookup", count), |b| {
        b.iter(|| TableMetrics::resolve(metrics, black_box(db), &tables[next()]).record())
    });
    group.bench_function(BenchmarkId::new("cache_by_id", count), |b| {
        b.iter(|| by_id[&tables[next()].id].record())
    });
    group.bench_function(BenchmarkId::new("attached_handles", count), |b| {
        b.iter(|| handles[next()].record())
    });
    group.finish();

    // Isolate formatting from the underlying Prometheus lookup on the same,
    // already populated counter vector. Match the production five-label order.
    let counter = IntCounterVec::new(
        Opts::new("rows", "rows"),
        &["txn_type", "db", "reducer", "table_id", "table_name"],
    )
    .unwrap();
    let db_label = db.to_hex();
    let counter_handles: Vec<_> = tables
        .iter()
        .map(|t| counter.with_label_values(&[WORKLOAD.as_ref(), db_label.as_ref(), REDUCER, &t.id_label, &t.name]))
        .collect();
    let mut group = c.benchmark_group("prometheus/row_counter");
    group.bench_function(BenchmarkId::new("format_and_lookup", count), |b| {
        b.iter(|| {
            let t = &tables[next()];
            counter
                .with_label_values(&[
                    WORKLOAD.as_ref(),
                    black_box(db).as_prometheus_str().as_ref(),
                    REDUCER,
                    t.id.as_prometheus_str().as_ref(),
                    &t.name,
                ])
                .inc();
        })
    });
    group.bench_function(BenchmarkId::new("preformatted_lookup", count), |b| {
        b.iter(|| {
            let t = &tables[next()];
            counter
                .with_label_values(&[WORKLOAD.as_ref(), db_label.as_ref(), REDUCER, &t.id_label, &t.name])
                .inc();
        })
    });
    group.bench_function(BenchmarkId::new("attached_handle", count), |b| {
        b.iter(|| counter_handles[next()].inc())
    });
}

fn bench(c: &mut Criterion) {
    let db = Identity::from_byte_array([0xa5; 32]);
    let metrics = DbMetrics::new();
    transaction_metrics(c, &db, &metrics);
    for tables in [1, 287] {
        table_metrics(c, &db, &metrics, tables);
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);
