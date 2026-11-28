**Title:** Pack fixed-width subscription snapshots directly from live table slots

**Branch:** [`perf/packed-snapshots`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/packed-snapshots) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/packed-snapshots) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/packed-snapshots?expand=1&title=Pack%20fixed-width%20subscription%20snapshots%20directly%20from%20live%20table%20slots&body=%23%20Description%20of%20Changes%0A%0ABuild%20an%20unfiltered%20fixed-width%20BSATN%20row%20list%20directly%20from%20live%20base-table%20slots.%20Use%20the%20static%20row%20layout%20to%20skip%20storage%20padding%20and%20deleted%20slots%20in%20scan%20order.%20Variable%20layouts%2C%20filtered%20plans%20and%20transaction-local%20overlays%20retain%20the%20existing%20path.%0A%0AOn%206%2C016%2C132%20locations%2C%20packing%20alone%20reduced%20v1%20host%20time%20from%20111%20to%2023%20ms%20and%20complete%20uncompressed%20localhost%20v2%20receipt%20from%20438%20to%20353%20ms.%20All%20216%20initial%20comparison%20requests%20agreed%20on%20row%20count%20and%20full-row%20digest.%20This%20PR%20changes%20neither%20WebSocket%20fragment%20size%20nor%20compression.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20low-level%20writes%20depend%20on%20the%20static%20layout%2C%20capacity%20reservation%20and%20transaction%20lifetime.%20Peak%20response%20size%20is%20not%20reduced.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20subscription%3A%3Amodule_subscription_actor%3A%3Atests%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--lib%20fixed_snapshot%0A%60%60%60)

---

# Description of Changes

Build an unfiltered fixed-width BSATN row list directly from live base-table slots. Use the static row layout to skip storage padding and deleted slots in scan order. Variable layouts, filtered plans and transaction-local overlays retain the existing path.

On 6,016,132 locations, packing alone reduced v1 host time from 111 to 23 ms and complete uncompressed localhost v2 receipt from 438 to 353 ms. All 216 initial comparison requests agreed on row count and full-row digest. This PR changes neither WebSocket fragment size nor compression.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

4/5 — low-level writes depend on the static layout, capacity reservation and transaction lifetime. Peak response size is not reduced.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib subscription::module_subscription_actor::tests
cargo test --locked -p spacetimedb-table --lib fixed_snapshot
```
