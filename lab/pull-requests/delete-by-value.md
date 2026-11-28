**Title:** Delete matching committed rows without staging a temporary copy

**Branch:** [`perf/delete-by-value`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/delete-by-value) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/delete-by-value) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/delete-by-value?expand=1&title=Delete%20matching%20committed%20rows%20without%20staging%20a%20temporary%20copy&body=%23%20Description%20of%20Changes%0A%0AWhen%20no%20insert%20table%20exists%20yet%2C%20probe%20an%20eligible%20committed%20unique%20key%20and%20compare%20the%20entire%20row%20before%20deleting.%20Unsupported%20layouts%2C%20missing%20keys%20and%20mismatches%20take%20the%20existing%20validated%20path.%0A%0AA%2032%2C768-row%20fixture%20measured%20singleton%20committed%20hits%20at%20842%20%E2%86%92%20221%20ns%2Fdelete.%20In%20batches%20of%2032%2C%20hits%20fell%20from%20232%20to%20155%20ns%2Fdelete%3B%20misses%20can%20pay%20for%20an%20extra%20probe.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20deleting%20by%20key%20alone%20would%20be%20incorrect%3B%20full-row%20equality%20and%20fallbacks%20preserve%20the%20old%20semantics.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0A%60%60%60)

---

# Description of Changes

When no insert table exists yet, probe an eligible committed unique key and compare the entire row before deleting. Unsupported layouts, missing keys and mismatches take the existing validated path.

A 32,768-row fixture measured singleton committed hits at 842 → 221 ns/delete. In batches of 32, hits fell from 232 to 155 ns/delete; misses can pay for an extra probe.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — deleting by key alone would be incorrect; full-row equality and fallbacks preserve the old semantics.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
```
