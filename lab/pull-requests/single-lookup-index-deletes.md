**Title:** Remove empty B-tree postings without a second key lookup

**Branch:** [`perf/single-lookup-index-deletes`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/single-lookup-index-deletes) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/single-lookup-index-deletes) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/single-lookup-index-deletes?expand=1&title=Remove%20empty%20B-tree%20postings%20without%20a%20second%20key%20lookup&body=%23%20Description%20of%20Changes%0A%0AReuse%20the%20occupied%20B-tree%20entry%20when%20deleting%20the%20last%20posting%20for%20supported%20copyable%20nonunique%20keys.%20Avoid%20searching%20for%20the%20key%20a%20second%20time%20to%20remove%20an%20empty%20entry.%0A%0AWith%20a%20u32%20secondary%20index%20and%2032%20rows%20per%20replacement%20commit%2C%20paired%20commit%20time%20fell%209%25.%20For%20composite%20keys%20with%20one%20row%20per%20key%2C%20commit%20time%20fell%20from%20708%20to%20618%20ns%2Finput%20row%3B%20shared%20keys%20did%20not%20show%20the%20same%20gain.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A2%2F5%20%E2%80%94%20affects%20deletion%20only%3B%20deleting%20one%20posting%20must%20preserve%20every%20other%20row%20under%20the%20key.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--lib%0A%60%60%60)

---

# Description of Changes

Reuse the occupied B-tree entry when deleting the last posting for supported copyable nonunique keys. Avoid searching for the key a second time to remove an empty entry.

With a u32 secondary index and 32 rows per replacement commit, paired commit time fell 9%. For composite keys with one row per key, commit time fell from 708 to 618 ns/input row; shared keys did not show the same gain.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

2/5 — affects deletion only; deleting one posting must preserve every other row under the key.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-table --lib
```
