**Title:** Drive unfiltered unique joins from the smaller input

**Branch:** [`perf/unique-join-order`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/unique-join-order) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/unique-join-order) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/unique-join-order?expand=1&title=Drive%20unfiltered%20unique%20joins%20from%20the%20smaller%20input&body=%23%20Description%20of%20Changes%0A%0AUse%20transaction%20row-count%20hints%20to%20drive%20eligible%20unfiltered%20unique-key%20joins%20from%20the%20smaller%20input.%20Keep%20projection%20positions%20and%20fall%20back%20to%20the%20existing%20order%20for%20unsupported%20plans%20or%20missing%20counts.%0A%0AOn%20a%20two-table%20idc-13%20replica%2C%20reversing%20the%20FROM%20order%20of%20the%20unfiltered%20location%2Fresource%20join%20produced%20the%20same%202%2C650%2C264%20initial%20seeks%20across%20both%20projections%2C%20with%201%2C325%2C132%20rows%20per%20table.%20The%20change%20addresses%20redundant%20probes%20caused%20by%20input%20order.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0AAdds%20an%20optional%20row-count%20hint%20with%20a%20default%20implementation%3B%20no%20SQL%20or%20client%20protocol%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20driver%20selection%20must%20preserve%20both%20projections%20and%20leave%20view%2C%20delta%20and%20nonunique%20plans%20alone.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-physical-plan%20--lib%0Acargo%20check%20--locked%20-p%20spacetimedb-core%20--lib%0A%60%60%60)

---

# Description of Changes

Use transaction row-count hints to drive eligible unfiltered unique-key joins from the smaller input. Keep projection positions and fall back to the existing order for unsupported plans or missing counts.

On a two-table idc-13 replica, reversing the FROM order of the unfiltered location/resource join produced the same 2,650,264 initial seeks across both projections, with 1,325,132 rows per table. The change addresses redundant probes caused by input order.

# API and ABI breaking changes

Adds an optional row-count hint with a default implementation; no SQL or client protocol change.

# Expected complexity level and risk

3/5 — driver selection must preserve both projections and leave view, delta and nonunique plans alone.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-physical-plan --lib
cargo check --locked -p spacetimedb-core --lib
```
