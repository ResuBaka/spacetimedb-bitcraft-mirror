**Title:** Use distinct index probes for ORs of literal equalities

**Branch:** [`perf/literal-or`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/literal-or) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/literal-or) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/literal-or?expand=1&title=Use%20distinct%20index%20probes%20for%20ORs%20of%20literal%20equalities&body=%23%20Description%20of%20Changes%0A%0ARecognize%20ORs%20of%20literal%20equalities%20on%20one%20indexed%20column.%20Sort%20and%20deduplicate%20keys%20before%20seeking%2C%20retain%20unrelated%20predicates%2C%20and%20account%20for%20the%20number%20of%20probes%20in%20row%20estimates.%0A%0AOn%20idc-13%2C%20a%2032-ID%20location%20query%20originally%20took%204.65%20s%20one-shot%20%2F%204.82%20s%20subscribed.%20On%20the%20patched%20mirror%20the%20same%20query%20shape%20took%200.34%20%2F%201.47%20ms%2C%20with%20one%20seek%20per%20distinct%20ID.%20These%20were%20live%20runs.%20This%20does%20not%20add%20%60IN%60%20syntax%20or%20remove%20the%20SQL%20length%20limit.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0AAdds%20an%20internal%20%60IndexProbe%60%20enum%20variant%3B%20SQL%20and%20wire%20formats%20are%20unchanged.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20covers%20base%20and%20delta%20scans%2C%20duplicate%20keys%2C%20and%20scan%20limits.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20indexed_or_initial_and_delta%0A%60%60%60)

---

# Description of Changes

Recognize ORs of literal equalities on one indexed column. Sort and deduplicate keys before seeking, retain unrelated predicates, and account for the number of probes in row estimates.

On idc-13, a 32-ID location query originally took 4.65 s one-shot / 4.82 s subscribed. On the patched mirror the same query shape took 0.34 / 1.47 ms, with one seek per distinct ID. These were live runs. This does not add `IN` syntax or remove the SQL length limit.

# API and ABI breaking changes

Adds an internal `IndexProbe` enum variant; SQL and wire formats are unchanged.

# Expected complexity level and risk

3/5 — covers base and delta scans, duplicate keys, and scan limits.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib indexed_or_initial_and_delta
```
