**Title:** Keep the first deleted row pointer inline

**Branch:** [`perf/inline-first-delete`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/inline-first-delete) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/inline-first-delete) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/inline-first-delete?expand=1&title=Keep%20the%20first%20deleted%20row%20pointer%20inline&body=%23%20Description%20of%20Changes%0A%0AStore%20a%20transaction%27s%20first%20distinct%20deleted%20pointer%20inline.%20Promote%20to%20page%20bitmaps%20only%20on%20a%20second%20distinct%20delete%2C%20keeping%20ordered%20iteration%20and%20undelete%20semantics.%0A%0AIn%20the%20isolated%20page-4095%20singleton%20fixture%2C%20heap%20usage%20fell%20from%2041%2C216%20bytes%20to%20zero%20and%20create%2Finsert%2Fdrop%20time%20from%202%2C593%20to%203.42%20ns.%20Two%20deletes%20on%20the%20same%20page%20became%20slightly%20more%20expensive%20%2811.19%20%E2%86%92%2013.90%20ns%2Frow%29.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20membership%2C%20removal%20and%20iteration%20must%20agree%20before%20and%20after%20promotion.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-datastore%20--features%20test%20--lib%0A%60%60%60)

---

# Description of Changes

Store a transaction's first distinct deleted pointer inline. Promote to page bitmaps only on a second distinct delete, keeping ordered iteration and undelete semantics.

In the isolated page-4095 singleton fixture, heap usage fell from 41,216 bytes to zero and create/insert/drop time from 2,593 to 3.42 ns. Two deletes on the same page became slightly more expensive (11.19 → 13.90 ns/row).

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — membership, removal and iteration must agree before and after promotion.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-datastore --features test --lib
```
