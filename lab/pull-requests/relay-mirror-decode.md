**Title:** Decode compressed mirror responses from a reader

**Branch:** [`perf/relay-mirror-decode`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/relay-mirror-decode) · [Review diff](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/compare/e6e34cfd81120964108fa589fd460307183ed3e4...perf/relay-mirror-decode) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/relay-mirror-decode?expand=1&title=Decode%20compressed%20mirror%20responses%20from%20a%20reader&body=%23%20Description%20of%20Changes%0A%0AThis%20branch%20is%20stacked%20on%20%60perf%2Frelay-bulk-bsatn%60.%0A%0ARead%20decompressed%20fields%20into%20the%20owned%20BSATN%20response%20without%20building%20a%20second%20complete%20payload.%20Decoding%20starts%20after%20the%20WebSocket%20message%20arrives.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20short%20reads%2C%20corrupt%20compressed%20input%20and%20large%20row%20fields%20must%20retain%20their%20existing%20behavior.%0A%0A%23%20Testing%0A%0AThe%20combined%20relay%20suite%20exercised%20compressed%20responses%2C%20short%20refills%20and%20truncated%20offset%20arrays.)

**Submission order:** After `perf/relay-bulk-bsatn`.

---

# Description of Changes

This branch is stacked on `perf/relay-bulk-bsatn`.

Read decompressed fields into the owned BSATN response without building a second complete payload. Decoding starts after the WebSocket message arrives.

# API and ABI breaking changes

No client wire-format or database schema change.

# Expected complexity level and risk

3/5 — short reads, corrupt compressed input and large row fields must retain their existing behavior.

# Testing

The combined relay suite exercised compressed responses, short refills and truncated offset arrays.
