**Title:** Retain secondary postings for small committed replacements

**Branch:** [`perf/reuse-secondary-postings`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/reuse-secondary-postings) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/reuse-secondary-postings) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/reuse-secondary-postings?expand=1&title=Retain%20secondary%20postings%20for%20small%20committed%20replacements&body=%23%20Description%20of%20Changes%0A%0AFor%20eligible%20one-%20or%20two-row%20replacements%2C%20reuse%20committed%20row%20slots%20when%20the%20nonunique%20integer%20secondary%20key%20is%20unchanged.%20Emit%20the%20normal%20old%20and%20new%20row%20images%20and%20fall%20back%20before%20mutating%20when%20the%20fast-path%20preconditions%20fail.%0A%0AFor%20unchanged%20secondary%20keys%2C%20median%20commit%20cost%20fell%20from%201%2C093%20to%20870%20ns%2Frow%20for%20singleton%20replacements%20and%20from%20856%20to%20614%20ns%2Frow%20for%20two-row%20replacements%20%2812%20alternating%20pairs%29.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20operates%20under%20the%20commit%20lock%20and%20must%20preserve%20row%20identity%2C%20all%20indexes%2C%20and%20the%20delete%2Finsert%20images%20delivered%20to%20subscribers.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0A%60%60%60)

---

# Description of Changes

For eligible one- or two-row replacements, reuse committed row slots when the nonunique integer secondary key is unchanged. Emit the normal old and new row images and fall back before mutating when the fast-path preconditions fail.

For unchanged secondary keys, median commit cost fell from 1,093 to 870 ns/row for singleton replacements and from 856 to 614 ns/row for two-row replacements (12 alternating pairs).

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

4/5 — operates under the commit lock and must preserve row identity, all indexes, and the delete/insert images delivered to subscribers.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
```
