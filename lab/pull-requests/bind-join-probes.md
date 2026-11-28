**Title:** Resolve the inner index once per unique join

**Branch:** [`perf/bind-join-probes`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/bind-join-probes) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/bind-join-probes) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/bind-join-probes?expand=1&title=Resolve%20the%20inner%20index%20once%20per%20unique%20join&body=%23%20Description%20of%20Changes%0A%0ABind%20the%20inner%20table%20and%20index%20lazily%20on%20the%20first%20outer%20row%20of%20a%20unique%20base-table%20join%2C%20then%20reuse%20that%20transaction-local%20lookup.%20Empty%20outer%20inputs%20do%20no%20work.%20Other%20stores%20can%20keep%20their%20normal%20point-scan%20implementation.%0A%0AFor%20a%201%2C901-row%20resource%2Fhealth%20join%20on%20the%20same%20database%20core%2C%20medians%20in%20two%20mirror%20pairs%20changed%20from%20378%2F365%20%C2%B5s%20to%20316%2F316%20%C2%B5s.%20Over%203%2C000%20joins%20the%20worker%20retired%2022%25%20fewer%20instructions%20with%20the%20same%20number%20of%20logical%20seeks.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A2%2F5%20%E2%80%94%20the%20lookup%20is%20scoped%20to%20one%20execution%20and%20does%20not%20cache%20rows%20across%20transactions.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20subscription%3A%3Amodule_subscription_actor%3A%3Atests%0A%60%60%60)

---

# Description of Changes

Bind the inner table and index lazily on the first outer row of a unique base-table join, then reuse that transaction-local lookup. Empty outer inputs do no work. Other stores can keep their normal point-scan implementation.

For a 1,901-row resource/health join on the same database core, medians in two mirror pairs changed from 378/365 µs to 316/316 µs. Over 3,000 joins the worker retired 22% fewer instructions with the same number of logical seeks.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

2/5 — the lookup is scoped to one execution and does not cache rows across transactions.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib subscription::module_subscription_actor::tests
```
