**Title:** Estimate literal index probes using the actual bucket size

**Branch:** [`perf/literal-admission`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/literal-admission) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/literal-admission) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/literal-admission?expand=1&title=Estimate%20literal%20index%20probes%20using%20the%20actual%20bucket%20size&body=%23%20Description%20of%20Changes%0A%0AUse%20the%20actual%20bucket%20size%20of%20a%20base-table%20literal%20point%20probe%20when%20estimating%20rows%20for%20admission.%20Read%20the%20posting%20count%20without%20enumerating%20the%20rows%3B%20keep%20statistical%20estimates%20when%20the%20key%20is%20not%20known.%0A%0AWith%20a%20configured%20limit%20of%20four%2C%20two%20chunk%20projections%20were%20admitted%20for%20empty%20and%20one-location%20chunks.%20A%201%2C024-location%20chunk%20was%20rejected%20with%20an%20estimate%20of%204%2C096%20instead%20of%20receiving%20the%20same%20average%20estimate%20as%20the%20empty%20chunk.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20wire%20change.%20Admission%20outcomes%20intentionally%20change%20for%20skewed%20literal%20keys.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20this%20changes%20which%20requests%20pass%20an%20existing%20row%20limit%2C%20not%20the%20rows%20returned%20by%20admitted%20requests.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20chunk_join_admission%0A%60%60%60)

---

# Description of Changes

Use the actual bucket size of a base-table literal point probe when estimating rows for admission. Read the posting count without enumerating the rows; keep statistical estimates when the key is not known.

With a configured limit of four, two chunk projections were admitted for empty and one-location chunks. A 1,024-location chunk was rejected with an estimate of 4,096 instead of receiving the same average estimate as the empty chunk.

# API and ABI breaking changes

No wire change. Admission outcomes intentionally change for skewed literal keys.

# Expected complexity level and risk

3/5 — this changes which requests pass an existing row limit, not the rows returned by admitted requests.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib chunk_join_admission
```
