**Title:** Skip empty subscription work before enqueue and protocol dispatch

**Branch:** [`perf/empty-broadcasts`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/empty-broadcasts) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/empty-broadcasts) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/empty-broadcasts?expand=1&title=Skip%20empty%20subscription%20work%20before%20enqueue%20and%20protocol%20dispatch&body=%23%20Description%20of%20Changes%0A%0ADo%20not%20enqueue%20a%20subscription%20send%20job%20with%20no%20recipients%2C%20updates%2C%20errors%20or%20caller%20acknowledgment.%20At%20dispatch%2C%20skip%20protocols%20with%20no%20work%3B%20continue%20publishing%20commit%20offsets%20and%20preserve%20FIFO%20delivery.%0A%0AWith%20the%20worker%20guard%20in%20place%2C%20the%20producer%20guard%20removed%20all%2032%2C768%20empty%20jobs%20in%20a%20fixture.%20No-subscriber%20evaluation%20fell%20from%20116.8%20to%2087.7%20ns%3B%20matching%20v1%2Fv2%20cases%20still%20delivered%20their%20jobs.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20empty%20payloads%20must%20not%20accidentally%20suppress%20caller-only%20or%20error-only%20messages.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-core%20--lib%20subscription%3A%3A%0A%60%60%60)

---

# Description of Changes

Do not enqueue a subscription send job with no recipients, updates, errors or caller acknowledgment. At dispatch, skip protocols with no work; continue publishing commit offsets and preserve FIFO delivery.

With the worker guard in place, the producer guard removed all 32,768 empty jobs in a fixture. No-subscriber evaluation fell from 116.8 to 87.7 ns; matching v1/v2 cases still delivered their jobs.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — empty payloads must not accidentally suppress caller-only or error-only messages.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-core --lib subscription::
```
