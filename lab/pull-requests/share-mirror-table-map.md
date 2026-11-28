**Title:** Share the mirror table-ID map across apply batches

**Branch:** [`perf/share-mirror-table-map`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/share-mirror-table-map) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/share-mirror-table-map) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/share-mirror-table-map?expand=1&title=Share%20the%20mirror%20table-ID%20map%20across%20apply%20batches&body=%23%20Description%20of%20Changes%0A%0AShare%20the%20immutable%20table-name-to-ID%20map%20with%20mirror%20sessions%20and%20apply%20batches%20through%20Arc%20instead%20of%20cloning%20the%20whole%20map%20for%20each%20batch.%0A%0AOn%20the%20full%20downstream%20relay%2C%20the%20clone%20appeared%20in%20274%20samples%20before%20the%20change%20and%20none%20after.%20Applier%3A%3Amaybe_start%20fell%20from%20294%20to%2024%20inclusive%20samples%20in%20the%20two%20live%20captures%3B%20the%20windows%20had%20different%20input%20traffic.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A1%2F5%20%E2%80%94%20ownership%20changes%3B%20table%20ID%20lookup%20semantics%20stay%20the%20same.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20check%20--locked%20-p%20spacetimedb-public-mirror-client%20--lib%0A%60%60%60)

---

# Description of Changes

Share the immutable table-name-to-ID map with mirror sessions and apply batches through Arc instead of cloning the whole map for each batch.

On the full downstream relay, the clone appeared in 274 samples before the change and none after. Applier::maybe_start fell from 294 to 24 inclusive samples in the two live captures; the windows had different input traffic.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

1/5 — ownership changes; table ID lookup semantics stay the same.

# Testing

Passed on this branch:

```sh
cargo check --locked -p spacetimedb-public-mirror-client --lib
```
