//! Admission gate and request log for `OneOffQuery` on public-mirror hosts.
//!
//! A mirror database runs one-off queries on the same single thread that
//! applies upstream transactions, so an expensive query stalls ingest for
//! that database, and enough of them starve the whole host. The gate decides,
//! without ever queueing, whether a query may run right now:
//!
//! 1. per-source-IP rate (token bucket),
//! 2. host 1-minute load average below a ceiling,
//! 3. a process-wide cap on in-flight queries,
//! 4. at most one in-flight query per database.
//!
//! A separate scan-size cap is enforced by the query planner
//! (see [`ScanLimitExceeded`]).
//!
//! Every request — admitted or not — is recorded: one `one_off_query {json}`
//! log line, plus an in-memory ring served by the mirror status sidecar.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;
use spacetimedb_lib::Identity;

/// How many recent requests the in-memory ring keeps.
const RING_CAPACITY: usize = 2000;
/// Query text is truncated to this many characters in the log.
const MAX_LOGGED_QUERY_CHARS: usize = 500;
/// Error text is truncated to this many characters in the log.
const MAX_LOGGED_ERROR_CHARS: usize = 200;
/// How often the background thread refreshes the load average.
const LOAD_SAMPLE_INTERVAL: Duration = Duration::from_secs(2);
/// Per-IP buckets are swept once the map grows past this many entries.
const BUCKET_SWEEP_THRESHOLD: usize = 4096;

#[derive(Debug, Clone)]
pub struct OneOffGateConfig {
    /// Admit only while the host's 1-minute load average is below this.
    /// `None` disables the load check.
    pub max_load: Option<f64>,
    /// In-flight one-off queries allowed across all databases.
    pub max_concurrent: usize,
    /// Reject queries whose estimated scan exceeds this many rows.
    /// `None` disables the check.
    pub max_scan_rows: Option<u64>,
    /// Queries per minute allowed per source IP. `None` disables the check.
    /// Connections with no known source IP are never rate limited.
    pub per_ip_per_min: Option<u32>,
}

impl Default for OneOffGateConfig {
    fn default() -> Self {
        Self {
            max_load: None,
            max_concurrent: 2,
            max_scan_rows: Some(500_000),
            per_ip_per_min: Some(30),
        }
    }
}

/// Why the gate refused a query. `Display` is the text sent to the client.
#[derive(Debug, Clone, PartialEq)]
pub enum OneOffReject {
    RateLimited { per_min: u32 },
    Load { load: f64, max: f64 },
    Busy { max_concurrent: usize },
    DatabaseBusy,
}

impl OneOffReject {
    pub fn outcome(&self) -> &'static str {
        match self {
            Self::RateLimited { .. } => "rejected_rate",
            Self::Load { .. } => "rejected_load",
            Self::Busy { .. } | Self::DatabaseBusy => "rejected_busy",
        }
    }
}

impl fmt::Display for OneOffReject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OneOffQuery unavailable: ")?;
        match self {
            Self::RateLimited { per_min } => write!(f, "rate limit of {per_min} queries/minute per IP exceeded")?,
            Self::Load { load, max } => write!(f, "server load {load:.2} is at or above {max:.2}")?,
            Self::Busy { max_concurrent } => write!(f, "{max_concurrent} queries already running")?,
            Self::DatabaseBusy => f.write_str("another query is already running on this database")?,
        }
        f.write_str("; retry later or use Subscribe")
    }
}

/// Planner-side rejection: the query's estimated scan is over the cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanLimitExceeded {
    pub estimate: u64,
    pub limit: u64,
}

impl fmt::Display for ScanLimitExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "OneOffQuery rejected: estimated scan of {} rows exceeds the limit of {} rows; \
             narrow the query with an indexed filter or use Subscribe",
            self.estimate, self.limit
        )
    }
}

impl std::error::Error for ScanLimitExceeded {}

/// One logged request.
#[derive(Debug, Clone, Serialize)]
pub struct OneOffRecord {
    /// RFC 3339 UTC timestamp of when the request finished (or was refused).
    pub ts: String,
    pub database: String,
    pub ip: Option<IpAddr>,
    pub identity: String,
    /// `v1.json`, `v1.bsatn` or `v2`.
    pub protocol: &'static str,
    /// `ok`, `error`, `rejected_load`, `rejected_busy`, `rejected_rate` or `rejected_scan`.
    pub outcome: &'static str,
    /// Time from receiving the message to the query starting on the database thread.
    pub queue_ms: f64,
    /// Time the query held the database thread.
    pub exec_ms: f64,
    pub rows_scanned: u64,
    pub bytes_scanned: u64,
    pub bytes_out: u64,
    /// Host 1-minute load average when the record was written.
    pub load1: f64,
    pub query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// What the caller knows about a request; the gate fills in the rest.
pub struct OneOffRecordInput<'a> {
    pub database: Identity,
    pub ip: Option<IpAddr>,
    pub identity: Identity,
    pub protocol: &'static str,
    pub outcome: &'static str,
    pub queue: Duration,
    pub exec: Duration,
    pub rows_scanned: u64,
    pub bytes_scanned: u64,
    pub bytes_out: u64,
    pub query: &'a str,
    pub error: Option<&'a str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OneOffSnapshot {
    pub max_load: Option<f64>,
    pub max_concurrent: usize,
    pub max_scan_rows: Option<u64>,
    pub per_ip_per_min: Option<u32>,
    pub load1: f64,
    pub in_flight: usize,
    /// Requests since process start, by outcome.
    pub totals: BTreeMap<&'static str, u64>,
    /// Most recent requests, newest first.
    pub recent: Vec<OneOffRecord>,
}

struct Bucket {
    tokens: f64,
    last: Instant,
}

#[derive(Default)]
struct State {
    in_flight: usize,
    busy_dbs: HashSet<Identity>,
    buckets: HashMap<IpAddr, Bucket>,
    ring: VecDeque<OneOffRecord>,
    totals: BTreeMap<&'static str, u64>,
    db_names: HashMap<Identity, String>,
}

pub struct OneOffGate {
    config: OneOffGateConfig,
    /// `f64` bits of the latest 1-minute load average.
    load1: AtomicU64,
    state: Mutex<State>,
}

impl fmt::Debug for OneOffGate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OneOffGate").field("config", &self.config).finish()
    }
}

/// Held while a query runs; releases its slots on drop.
pub struct OneOffPermit {
    gate: Arc<OneOffGate>,
    database: Identity,
}

impl Drop for OneOffPermit {
    fn drop(&mut self) {
        let mut state = self.gate.state.lock();
        state.in_flight = state.in_flight.saturating_sub(1);
        state.busy_dbs.remove(&self.database);
    }
}

impl OneOffGate {
    pub fn new(config: OneOffGateConfig) -> Arc<Self> {
        Arc::new(Self {
            config,
            load1: AtomicU64::new(0f64.to_bits()),
            state: Mutex::new(State::default()),
        })
    }

    pub fn config(&self) -> &OneOffGateConfig {
        &self.config
    }

    /// Start the background load sampler. Uses its own OS thread so the
    /// reading stays fresh even when the async runtime is starved — which is
    /// exactly when the gate matters.
    pub fn spawn_load_sampler(self: &Arc<Self>) {
        self.set_load1(sysinfo::System::load_average().one);
        let gate = Arc::downgrade(self);
        let spawned = std::thread::Builder::new()
            .name("one-off-load".into())
            .spawn(move || loop {
                std::thread::sleep(LOAD_SAMPLE_INTERVAL);
                let Some(gate) = gate.upgrade() else { break };
                gate.set_load1(sysinfo::System::load_average().one);
            });
        if let Err(e) = spawned {
            log::error!("one-off gate: failed to spawn load sampler: {e}");
        }
    }

    pub fn set_load1(&self, load: f64) {
        self.load1.store(load.to_bits(), Ordering::Relaxed);
    }

    pub fn load1(&self) -> f64 {
        f64::from_bits(self.load1.load(Ordering::Relaxed))
    }

    /// Name to log for `database` instead of its hex identity.
    pub fn register_database(&self, database: Identity, name: &str) {
        self.state.lock().db_names.insert(database, name.to_owned());
    }

    /// Decide whether a query may run now. Never blocks or queues.
    pub fn admit(self: &Arc<Self>, database: Identity, ip: Option<IpAddr>) -> Result<OneOffPermit, OneOffReject> {
        self.admit_at(database, ip, Instant::now())
    }

    fn admit_at(
        self: &Arc<Self>,
        database: Identity,
        ip: Option<IpAddr>,
        now: Instant,
    ) -> Result<OneOffPermit, OneOffReject> {
        let mut state = self.state.lock();

        // Rate first: a client hammering the gate keeps spending its own
        // tokens whether or not the host has room.
        if let (Some(per_min), Some(ip)) = (self.config.per_ip_per_min, ip) {
            let capacity = f64::from(per_min);
            if state.buckets.len() > BUCKET_SWEEP_THRESHOLD {
                state
                    .buckets
                    .retain(|_, b| now.saturating_duration_since(b.last) < Duration::from_secs(120));
            }
            let bucket = state.buckets.entry(ip).or_insert(Bucket {
                tokens: capacity,
                last: now,
            });
            let elapsed = now.saturating_duration_since(bucket.last).as_secs_f64();
            bucket.tokens = (bucket.tokens + elapsed * capacity / 60.0).min(capacity);
            bucket.last = now;
            if bucket.tokens < 1.0 {
                return Err(OneOffReject::RateLimited { per_min });
            }
            bucket.tokens -= 1.0;
        }

        if let Some(max) = self.config.max_load {
            let load = self.load1();
            if load >= max {
                return Err(OneOffReject::Load { load, max });
            }
        }

        if state.in_flight >= self.config.max_concurrent {
            return Err(OneOffReject::Busy {
                max_concurrent: self.config.max_concurrent,
            });
        }
        if !state.busy_dbs.insert(database) {
            return Err(OneOffReject::DatabaseBusy);
        }
        state.in_flight += 1;

        Ok(OneOffPermit {
            gate: Arc::clone(self),
            database,
        })
    }

    /// Log one request and keep it in the ring.
    pub fn record(&self, input: OneOffRecordInput<'_>) {
        let mut state = self.state.lock();
        let record = OneOffRecord {
            ts: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            database: state
                .db_names
                .get(&input.database)
                .cloned()
                .unwrap_or_else(|| input.database.to_hex().to_string()),
            ip: input.ip,
            identity: input.identity.to_hex().to_string(),
            protocol: input.protocol,
            outcome: input.outcome,
            queue_ms: millis(input.queue),
            exec_ms: millis(input.exec),
            rows_scanned: input.rows_scanned,
            bytes_scanned: input.bytes_scanned,
            bytes_out: input.bytes_out,
            load1: (self.load1() * 100.0).round() / 100.0,
            query: truncate_chars(input.query, MAX_LOGGED_QUERY_CHARS),
            error: input.error.map(|e| truncate_chars(e, MAX_LOGGED_ERROR_CHARS)),
        };
        *state.totals.entry(record.outcome).or_default() += 1;
        if state.ring.len() >= RING_CAPACITY {
            state.ring.pop_front();
        }
        state.ring.push_back(record.clone());
        drop(state);

        match serde_json::to_string(&record) {
            Ok(json) => log::info!("one_off_query {json}"),
            Err(e) => log::warn!("one_off_query: failed to serialize record: {e}"),
        }
    }

    pub fn snapshot(&self) -> OneOffSnapshot {
        let state = self.state.lock();
        OneOffSnapshot {
            max_load: self.config.max_load,
            max_concurrent: self.config.max_concurrent,
            max_scan_rows: self.config.max_scan_rows,
            per_ip_per_min: self.config.per_ip_per_min,
            load1: self.load1(),
            in_flight: state.in_flight,
            totals: state.totals.clone(),
            recent: state.ring.iter().rev().cloned().collect(),
        }
    }
}

fn millis(d: Duration) -> f64 {
    (d.as_secs_f64() * 1_000_000.0).round() / 1000.0
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => format!("{}…", &s[..idx]),
        None => s.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(n: u8) -> Identity {
        Identity::from_byte_array([n; 32])
    }

    fn ip(last: u8) -> Option<IpAddr> {
        Some(IpAddr::from([203, 0, 113, last]))
    }

    fn gate(config: OneOffGateConfig) -> Arc<OneOffGate> {
        OneOffGate::new(config)
    }

    fn unlimited() -> OneOffGateConfig {
        OneOffGateConfig {
            max_load: None,
            max_concurrent: 100,
            max_scan_rows: None,
            per_ip_per_min: None,
        }
    }

    #[test]
    fn load_at_or_above_ceiling_rejects_and_below_admits() {
        let g = gate(OneOffGateConfig {
            max_load: Some(8.0),
            ..unlimited()
        });
        g.set_load1(7.99);
        assert!(g.admit(db(1), ip(1)).is_ok());
        g.set_load1(8.0);
        assert_eq!(
            g.admit(db(1), ip(1)).err(),
            Some(OneOffReject::Load { load: 8.0, max: 8.0 })
        );
        g.set_load1(3.0);
        assert!(g.admit(db(1), ip(1)).is_ok());
    }

    #[test]
    fn concurrency_cap_is_released_when_permit_drops() {
        let g = gate(OneOffGateConfig {
            max_concurrent: 2,
            ..unlimited()
        });
        let a = g.admit(db(1), ip(1)).unwrap();
        let _b = g.admit(db(2), ip(1)).unwrap();
        assert_eq!(
            g.admit(db(3), ip(1)).err(),
            Some(OneOffReject::Busy { max_concurrent: 2 })
        );
        drop(a);
        assert!(g.admit(db(3), ip(1)).is_ok());
        assert_eq!(g.snapshot().in_flight, 1);
    }

    #[test]
    fn one_query_per_database_at_a_time() {
        let g = gate(unlimited());
        let a = g.admit(db(1), ip(1)).unwrap();
        assert_eq!(g.admit(db(1), ip(2)).err(), Some(OneOffReject::DatabaseBusy));
        assert!(g.admit(db(2), ip(2)).is_ok());
        drop(a);
        assert!(g.admit(db(1), ip(2)).is_ok());
    }

    #[test]
    fn per_ip_bucket_limits_then_refills() {
        let g = gate(OneOffGateConfig {
            per_ip_per_min: Some(3),
            ..unlimited()
        });
        let t0 = Instant::now();
        for _ in 0..3 {
            assert!(g.admit_at(db(1), ip(1), t0).is_ok());
        }
        assert_eq!(
            g.admit_at(db(1), ip(1), t0).err(),
            Some(OneOffReject::RateLimited { per_min: 3 })
        );
        // A different IP has its own bucket; an unknown IP is never limited.
        assert!(g.admit_at(db(1), ip(2), t0).is_ok());
        assert!(g.admit_at(db(1), None, t0).is_ok());
        // 3/min refills one token every 20 s.
        assert!(g.admit_at(db(1), ip(1), t0 + Duration::from_secs(19)).is_err());
        assert!(g.admit_at(db(1), ip(1), t0 + Duration::from_secs(41)).is_ok());
    }

    #[test]
    fn rejected_requests_do_not_hold_slots() {
        let g = gate(OneOffGateConfig {
            max_load: Some(1.0),
            max_concurrent: 1,
            ..unlimited()
        });
        g.set_load1(5.0);
        assert!(g.admit(db(1), ip(1)).is_err());
        g.set_load1(0.0);
        assert!(g.admit(db(1), ip(1)).is_ok());
    }

    #[test]
    fn record_keeps_newest_first_counts_outcomes_and_truncates() {
        let g = gate(unlimited());
        g.register_database(db(7), "idc-7");
        let long_query = "x".repeat(MAX_LOGGED_QUERY_CHARS + 50);
        for (outcome, query) in [("ok", "select * from a"), ("rejected_load", long_query.as_str())] {
            g.record(OneOffRecordInput {
                database: db(7),
                ip: ip(9),
                identity: db(1),
                protocol: "v2",
                outcome,
                queue: Duration::from_micros(1500),
                exec: Duration::from_millis(12),
                rows_scanned: 10,
                bytes_scanned: 100,
                bytes_out: 50,
                query,
                error: None,
            });
        }
        let snap = g.snapshot();
        assert_eq!(snap.totals.get("ok"), Some(&1));
        assert_eq!(snap.totals.get("rejected_load"), Some(&1));
        assert_eq!(snap.recent.len(), 2);
        assert_eq!(snap.recent[0].outcome, "rejected_load");
        assert_eq!(snap.recent[0].query.chars().count(), MAX_LOGGED_QUERY_CHARS + 1);
        assert_eq!(snap.recent[1].database, "idc-7");
        assert_eq!(snap.recent[1].queue_ms, 1.5);
        assert_eq!(snap.recent[1].exec_ms, 12.0);
        assert_eq!(snap.recent[1].ip, ip(9));
    }

    #[test]
    fn ring_is_bounded() {
        let g = gate(unlimited());
        for _ in 0..RING_CAPACITY + 10 {
            g.record(OneOffRecordInput {
                database: db(1),
                ip: None,
                identity: db(1),
                protocol: "v1.json",
                outcome: "ok",
                queue: Duration::ZERO,
                exec: Duration::ZERO,
                rows_scanned: 0,
                bytes_scanned: 0,
                bytes_out: 0,
                query: "select 1",
                error: None,
            });
        }
        let snap = g.snapshot();
        assert_eq!(snap.recent.len(), RING_CAPACITY);
        assert_eq!(snap.totals.get("ok"), Some(&(RING_CAPACITY as u64 + 10)));
    }
}
