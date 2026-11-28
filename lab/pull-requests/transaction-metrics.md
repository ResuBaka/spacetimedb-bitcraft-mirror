**Title:** Cache transaction metric handles and benchmark warm reporting

**Branch:** [`perf/transaction-metrics`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/transaction-metrics) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/transaction-metrics) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/transaction-metrics?expand=1&title=Cache%20transaction%20metric%20handles%20and%20benchmark%20warm%20reporting&body=%23%20Description%20of%20Changes%0A%0AReuse%20Prometheus%20handles%20across%20reports%20with%20matching%20transaction%20labels%20and%20table%20identities.%20On%20a%20cache%20miss%2C%20resolve%20the%20usual%20metric%20vectors.%20Include%20a%20Criterion%20benchmark%20for%20warm%20reporting%20and%20invalidate%20table%20entries%20on%20drop.%0A%0AIn%20the%20paired%20profiling%20captures%2C%20TxMetrics%3A%3Areport%20accounted%20for%203.99%25%20then%200.95%25%20of%20sampled%20stacks.%20Warm%20benchmark%20lookups%20show%20why%20retaining%20handles%20helps%3B%20the%20separate%20live%20windows%20do%20not%20establish%20an%20end-to-end%20throughput%20gain.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20cache%20keys%2C%20locking%20and%20invalidation%20must%20keep%20metrics%20attached%20to%20the%20correct%20workload%2C%20reducer%20and%20table.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0Acargo%20check%20--locked%20-p%20spacetimedb-datastore%20--bench%20prometheus%0A%60%60%60)

---

# Description of Changes

Reuse Prometheus handles across reports with matching transaction labels and table identities. On a cache miss, resolve the usual metric vectors. Include a Criterion benchmark for warm reporting and invalidate table entries on drop.

In the paired profiling captures, TxMetrics::report accounted for 3.99% then 0.95% of sampled stacks. Warm benchmark lookups show why retaining handles helps; the separate live windows do not establish an end-to-end throughput gain.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — cache keys, locking and invalidation must keep metrics attached to the correct workload, reducer and table.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
cargo check --locked -p spacetimedb-datastore --bench prometheus
```
