**Title:** Route unique-join subscription updates by the changed table

**Branch:** [`perf/route-chunk-joins`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/route-chunk-joins) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/route-chunk-joins) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/route-chunk-joins?expand=1&title=Route%20unique-join%20subscription%20updates%20by%20the%20changed%20table&body=%23%20Description%20of%20Changes%0A%0ARegister%20the%20pruning%20edge%20for%20a%20unique%20join%20against%20the%20changed%20table%20regardless%20of%20which%20side%20is%20projected.%20Keep%20the%20table-wide%20fallback%20when%20an%20alternative%20plan%20%28including%20RLS%29%20is%20not%20covered.%20Preserve%20each%20chunk%27s%20subscription%20handle.%0A%0AWith%20both%20original%20projections%20held%20on%206%2C855%20chunks%2C%20update-executor%20seeks%20per%20resource%20insert%20went%20from%2054%2C864%20to%2032.53%20in%20two%20live%20windows.%20This%20counter%20excludes%20routing%20lookups%3B%20it%20is%20not%20a%20wall-clock%20speedup.%20Initial%20scan%20work%20was%20essentially%20unchanged.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20routing%20must%20not%20drop%20deletes%2C%20moves%2C%20updates%20to%20either%20side%20or%20results%20from%20alternative%20authorization%20plans.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20subscription%3A%3Amodule_subscription_actor%3A%3Atests%0A%60%60%60)

---

# Description of Changes

Register the pruning edge for a unique join against the changed table regardless of which side is projected. Keep the table-wide fallback when an alternative plan (including RLS) is not covered. Preserve each chunk's subscription handle.

With both original projections held on 6,855 chunks, update-executor seeks per resource insert went from 54,864 to 32.53 in two live windows. This counter excludes routing lookups; it is not a wall-clock speedup. Initial scan work was essentially unchanged.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

4/5 — routing must not drop deletes, moves, updates to either side or results from alternative authorization plans.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib subscription::module_subscription_actor::tests
```
