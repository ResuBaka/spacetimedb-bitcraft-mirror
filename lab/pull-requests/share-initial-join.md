**Title:** Share the initial lookup for complementary join projections

**Branch:** [`perf/share-initial-join`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/share-initial-join) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/share-initial-join) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/share-initial-join?expand=1&title=Share%20the%20initial%20lookup%20for%20complementary%20join%20projections&body=%23%20Description%20of%20Changes%0A%0AWhen%20a%20single%20registration%20contains%20complementary%20projections%20of%20the%20same%20eligible%20unique%20point%20join%2C%20traverse%20the%20join%20once%20and%20build%20both%20row%20lists.%20Both%20SQL%20strings%20still%20pass%20authorization%20and%20row%20admission%20separately.%0A%0AAcross%2013%2C710%20live%20chunk%20queries%2C%20initial%20seeks%20fell%20from%2012.04M%20to%206.02M.%20A%20populated%20chunk%20improved%20from%201.61%20to%201.08%20ms%20median%20server%20time%3B%20cumulative%20client%20registration%20was%208.36%20vs%208.48%20s.%20This%20removes%20work%20but%20did%20not%20improve%20full-loop%20wall%20time%20in%20this%20run.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20match%20equivalent%20executable%20inputs%2C%20keep%20per-query%20accounting%2C%20and%20exclude%20view%20projections%20and%20unsupported%20subscription%20paths.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20paired_chunk_snapshot%0A%60%60%60)

---

# Description of Changes

When a single registration contains complementary projections of the same eligible unique point join, traverse the join once and build both row lists. Both SQL strings still pass authorization and row admission separately.

Across 13,710 live chunk queries, initial seeks fell from 12.04M to 6.02M. A populated chunk improved from 1.61 to 1.08 ms median server time; cumulative client registration was 8.36 vs 8.48 s. This removes work but did not improve full-loop wall time in this run.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

4/5 — match equivalent executable inputs, keep per-query accounting, and exclude view projections and unsupported subscription paths.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib paired_chunk_snapshot
```
