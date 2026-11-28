**Title:** Reuse the committed unique-key probe during insert validation

**Branch:** [`perf/reuse-unique-insert-probe`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/reuse-unique-insert-probe) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/reuse-unique-insert-probe) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/reuse-unique-insert-probe?expand=1&title=Reuse%20the%20committed%20unique-key%20probe%20during%20insert%20validation&body=%23%20Description%20of%20Changes%0A%0AReuse%20the%20first%20committed%20unique-key%20probe%20to%20check%20for%20an%20identical%20row%20and%20enforce%20that%20constraint.%20Remaining%20unique%20constraints%20are%20still%20checked%20when%20a%20deleted%20key%20permits%20a%20replacement.%0A%0AFor%2032%2C768%20rows%20in%20batches%20of%2032%2C%20staging%20a%20unique%20u64%20insert%20fell%20from%20254%20to%20197%20ns%2Frow%3B%20staging%20a%20replacement%20insert%20fell%20from%20260%20to%20195%20ns%2Frow.%20These%20figures%20exclude%20commit%20time.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20undelete%2C%20a%20conflicting%20live%20row%20and%20a%20conflict%20on%20a%20second%20unique%20key%20must%20remain%20distinguishable.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0A%60%60%60)

---

# Description of Changes

Reuse the first committed unique-key probe to check for an identical row and enforce that constraint. Remaining unique constraints are still checked when a deleted key permits a replacement.

For 32,768 rows in batches of 32, staging a unique u64 insert fell from 254 to 197 ns/row; staging a replacement insert fell from 260 to 195 ns/row. These figures exclude commit time.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — undelete, a conflicting live row and a conflict on a second unique key must remain distinguishable.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
```
