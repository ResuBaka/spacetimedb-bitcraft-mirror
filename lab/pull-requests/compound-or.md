**Title:** Use a shared index for ORs of compound predicates

**Branch:** [`perf/compound-or`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/compound-or) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/compound-or) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/compound-or?expand=1&title=Use%20a%20shared%20index%20for%20ORs%20of%20compound%20predicates&body=%23%20Description%20of%20Changes%0A%0ADepends%20on%20%60perf%2Fliteral-or%60%20%28submit%20after%20that%20change%20merges%29.%0A%0AFor%20%60%28a%20%3D%201%20AND%20b%20%3D%202%29%20OR%20%28a%20%3D%203%20AND%20b%20%3D%204%29%60%2C%20seek%20the%20distinct%20candidate%20keys%20when%20every%20branch%20supplies%20a%20complete%20literal%20key%20on%20the%20same%20index.%20Keep%20the%20original%20predicate%20if%20any%20branch%20has%20residual%20conditions.%20This%20preserves%20pairings%20and%20prevents%20overlapping%20branches%20from%20producing%20duplicate%20rows.%0A%0AOn%20a%20frozen%206.02M-row%20location%20table%2C%20two%20chunk%2Fdimension%20branches%20returned%20the%20same%201%2C201%20rows.%20Two%20index%20seeks%20replaced%20the%20scan%3A%20median%20one-shot%20server%20time%20365%20%E2%86%92%200.29%20ms%3B%20complete%20uncompressed%20v2%20initial%20reply%20355%20%E2%86%92%201.49%20ms.%20A%20held-subscription%20replay%20of%20800%20writes%20matched%20all%2017%20updates%20and%2068%20changed%20rows.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20correctness%20depends%20on%20every%20branch%20having%20an%20index%20key%20and%20retaining%20residual%20predicates.%20No%20cross-index%20union%20or%20change%20to%20the%20delta%20evaluator.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20compound_or_keeps_key_value_pairs_on_subscribe_and_update%0Acargo%20test%20--locked%20-p%20spacetimedb-physical-plan%20--lib%0A%60%60%60)

---

# Description of Changes

Depends on `perf/literal-or` (submit after that change merges).

For `(a = 1 AND b = 2) OR (a = 3 AND b = 4)`, seek the distinct candidate keys when every branch supplies a complete literal key on the same index. Keep the original predicate if any branch has residual conditions. This preserves pairings and prevents overlapping branches from producing duplicate rows.

On a frozen 6.02M-row location table, two chunk/dimension branches returned the same 1,201 rows. Two index seeks replaced the scan: median one-shot server time 365 → 0.29 ms; complete uncompressed v2 initial reply 355 → 1.49 ms. A held-subscription replay of 800 writes matched all 17 updates and 68 changed rows.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — correctness depends on every branch having an index key and retaining residual predicates. No cross-index union or change to the delta evaluator.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib compound_or_keeps_key_value_pairs_on_subscribe_and_update
cargo test --locked -p spacetimedb-physical-plan --lib
```
