**Title:** Seek bounded unique u64 ranges instead of filtering a table scan

**Branch:** [`perf/bounded-ranges`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/bounded-ranges) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/bounded-ranges) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/bounded-ranges?expand=1&title=Seek%20bounded%20unique%20u64%20ranges%20instead%20of%20filtering%20a%20table%20scan&body=%23%20Description%20of%20Changes%0A%0ADepends%20on%20%60perf%2Fliteral-or%60%20%28submit%20after%20that%20change%20merges%29.%0A%0ACombine%20lower%20and%20upper%20bounds%20on%20a%20unique%20u64%20B-tree%20into%20one%20bounded%20cursor.%20Normalize%20exclusive%20endpoints%20without%20wrapping%2C%20retain%20other%20predicates%2C%20and%20specialize%20field%2Fliteral%20comparisons.%20Cap%20the%20numerical%20window%20at%20262%2C144%20keys.%0A%0AIn%20frozen%20idc-13%20one-shot%20measurements%2C%20a%2064-ID%20window%20fell%20from%20398%20ms%20to%2071%20%C2%B5s.%20A%20separate%20comparison%20at%20262%2C144%20keys%20%28187%2C991%20rows%20returned%29%20fell%20from%20291%20ms%20with%20the%20previous%204%2C096-key%20cutoff%20to%202.98%20ms%20with%20one%20cursor.%20Serial%20paging%20and%20a%20four-worker%20experiment%20were%20both%20slower.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20strict%20and%20inclusive%20bounds%2C%20overflow%2C%20and%20fallback%20on%20unsupported%20index%20types%20affect%20which%20rows%20are%20returned.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-physical-plan%20--lib%0A%60%60%60)

---

# Description of Changes

Depends on `perf/literal-or` (submit after that change merges).

Combine lower and upper bounds on a unique u64 B-tree into one bounded cursor. Normalize exclusive endpoints without wrapping, retain other predicates, and specialize field/literal comparisons. Cap the numerical window at 262,144 keys.

In frozen idc-13 one-shot measurements, a 64-ID window fell from 398 ms to 71 µs. A separate comparison at 262,144 keys (187,991 rows returned) fell from 291 ms with the previous 4,096-key cutoff to 2.98 ms with one cursor. Serial paging and a four-worker experiment were both slower.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — strict and inclusive bounds, overflow, and fallback on unsupported index types affect which rows are returned.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-physical-plan --lib
```
