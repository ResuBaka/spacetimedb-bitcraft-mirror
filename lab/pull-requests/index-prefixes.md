**Title:** Use leading B-tree columns and prefer complete unique keys

**Branch:** [`perf/index-prefixes`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/index-prefixes) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/index-prefixes) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/index-prefixes?expand=1&title=Use%20leading%20B-tree%20columns%20and%20prefer%20complete%20unique%20keys&body=%23%20Description%20of%20Changes%0A%0ADepends%20on%20%60perf%2Fbounded-ranges%60%20%28submit%20after%20that%20change%20merges%29.%0A%0AUse%20the%20leading%20integer%20columns%20of%20a%20composite%20B-tree%20to%20form%20a%20bounded%20scan%2C%20keep%20strict%20comparisons%20as%20residuals%20where%20needed%2C%20and%20prefer%20an%20exact%20unique%20key%20when%20several%20indexes%20match.%20Admit%20bounded%20runs%20of%20up%20to%20eight%20nonunique%20u64%20keys.%0A%0AOn%20the%20frozen%20mirror%2C%20%60location_state%20WHERE%20x%20%3D%2020312%20AND%20z%20%3D%2016157%60%20fell%20from%20189%20ms%20to%2048%20%C2%B5s%20one-shot%3B%20a%20two-chunk%20range%20fell%20from%20285%20ms%20to%2082%20%C2%B5s.%20Complete%20row%20digests%20matched.%20These%20gains%20are%20for%20the%20initial%20read%2C%20not%20ongoing%20updates.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20index%20column%20order%2C%20signed%20endpoints%20and%20residual%20predicates%20matter%3B%20partial%20hash%20and%20suffix-only%20probes%20must%20fall%20back.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-physical-plan%20--lib%0A%60%60%60)

---

# Description of Changes

Depends on `perf/bounded-ranges` (submit after that change merges).

Use the leading integer columns of a composite B-tree to form a bounded scan, keep strict comparisons as residuals where needed, and prefer an exact unique key when several indexes match. Admit bounded runs of up to eight nonunique u64 keys.

On the frozen mirror, `location_state WHERE x = 20312 AND z = 16157` fell from 189 ms to 48 µs one-shot; a two-chunk range fell from 285 ms to 82 µs. Complete row digests matched. These gains are for the initial read, not ongoing updates.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — index column order, signed endpoints and residual predicates matter; partial hash and suffix-only probes must fall back.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-physical-plan --lib
```
