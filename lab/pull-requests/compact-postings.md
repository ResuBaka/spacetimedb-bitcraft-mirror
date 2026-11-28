**Title:** Store two nonunique index postings inline

**Branch:** [`perf/compact-postings`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/compact-postings) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/compact-postings) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/compact-postings?expand=1&title=Store%20two%20nonunique%20index%20postings%20inline&body=%23%20Description%20of%20Changes%0A%0AReduce%20a%20nonunique%20B-tree%20or%20hash%20index%20entry%20from%2032%20to%2024%20bytes.%20Keep%20up%20to%20two%20row%20pointers%20inline%3B%20spill%20larger%20lists%20and%20preserve%20capacity%20across%20churn%20around%20the%20spill%20threshold.%0A%0AOn%20two%20live%20idc-13%20mirror%20pairs%2C%20allocated%20heap%20fell%20from%201%2C607.1%20to%201%2C507.2%20MiB%20and%20from%201%2C604.2%20to%201%2C504.5%20MiB.%20The%20location%20coordinate%20index%20alone%20had%20over%201.34M%20two-row%20buckets.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20insertion%2C%20deletion%20and%20iteration%20must%20all%20agree%20across%20inline%2C%20spilled%20and%20promoted%20representations.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--lib%0A%60%60%60)

---

# Description of Changes

Reduce a nonunique B-tree or hash index entry from 32 to 24 bytes. Keep up to two row pointers inline; spill larger lists and preserve capacity across churn around the spill threshold.

On two live idc-13 mirror pairs, allocated heap fell from 1,607.1 to 1,507.2 MiB and from 1,604.2 to 1,504.5 MiB. The location coordinate index alone had over 1.34M two-row buckets.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — insertion, deletion and iteration must all agree across inline, spilled and promoted representations.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-table --lib
```
