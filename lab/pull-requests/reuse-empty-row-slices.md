**Title:** Reuse empty transaction row slices per writer thread

**Branch:** [`perf/reuse-empty-row-slices`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/reuse-empty-row-slices) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/reuse-empty-row-slices) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/reuse-empty-row-slices?expand=1&title=Reuse%20empty%20transaction%20row%20slices%20per%20writer%20thread&body=%23%20Description%20of%20Changes%0A%0AReuse%20a%20thread-local%20empty%20Arc%20slice%20for%20missing%20transaction%20row%20images.%20Keep%20the%20public%20insert%20and%20delete%20fields%20as%20Arc%20slices%20without%20making%20every%20writer%20contend%20on%20a%20process-wide%20refcount.%0A%0AAfter%20warmup%2C%20one-table%20transactions%20went%20from%20two%20allocations%20to%20zero%20in%20the%20row-image%20fixture%3B%20six-table%20transactions%20went%20from%2015%20to%20three.%20At%20eight%20writers%20%2F%20six%20tables%2C%20the%20thread-local%20variant%20measured%20416%20ns%2Ftransaction%20vs%20450%20ns%20baseline.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A2%2F5%20%E2%80%94%20affects%20empty%20slices%20only%3B%20nonempty%20images%20retain%20normal%20ownership.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0A%60%60%60)

---

# Description of Changes

Reuse a thread-local empty Arc slice for missing transaction row images. Keep the public insert and delete fields as Arc slices without making every writer contend on a process-wide refcount.

After warmup, one-table transactions went from two allocations to zero in the row-image fixture; six-table transactions went from 15 to three. At eight writers / six tables, the thread-local variant measured 416 ns/transaction vs 450 ns baseline.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

2/5 — affects empty slices only; nonempty images retain normal ownership.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
```
