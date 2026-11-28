**Title:** Collect committed deletes directly into their final Arc slice

**Branch:** [`perf/collect-deletes-directly`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/collect-deletes-directly) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/collect-deletes-directly) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/collect-deletes-directly?expand=1&title=Collect%20committed%20deletes%20directly%20into%20their%20final%20Arc%20slice&body=%23%20Description%20of%20Changes%0A%0AUse%20the%20known%20delete%20count%20to%20collect%20committed%20row%20images%20directly%20into%20their%20final%20Arc%20slice.%20This%20removes%20an%20intermediate%20allocation%20in%20the%20mirror%20fork%27s%20merge%20path.%0A%0AIn%20the%20controlled%20commit%20fixture%2C%20batches%20of%2032%20and%20128%20updates%20improved%20by%203.6%25%20and%203.1%25%2C%20respectively%3B%20no%20measurable%20singleton%20improvement.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A2%2F5%20%E2%80%94%20relies%20on%20the%20committed%20delete%20count%20matching%20the%20iterator%20length.%20This%20backport%20is%20specific%20to%20the%20mirror%27s%20merge%20implementation.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0A%60%60%60)

---

# Description of Changes

Use the known delete count to collect committed row images directly into their final Arc slice. This removes an intermediate allocation in the mirror fork's merge path.

In the controlled commit fixture, batches of 32 and 128 updates improved by 3.6% and 3.1%, respectively; no measurable singleton improvement.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

2/5 — relies on the committed delete count matching the iterator length. This backport is specific to the mirror's merge implementation.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
```
