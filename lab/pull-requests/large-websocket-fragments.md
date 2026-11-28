**Title:** Use larger WebSocket fragments for encoded payloads of at least 1 MiB

**Branch:** [`perf/large-websocket-fragments`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/large-websocket-fragments) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/large-websocket-fragments) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/large-websocket-fragments?expand=1&title=Use%20larger%20WebSocket%20fragments%20for%20encoded%20payloads%20of%20at%20least%201%20MiB&body=%23%20Description%20of%20Changes%0A%0ATransport%20trial%2C%20separate%20from%20query%20planning%20and%20row%20packing%3A%20use%2032%20KiB%20fragments%20instead%20of%204%20KiB%20for%20encoded%20WebSocket%20messages%20of%20at%20least%201%20MiB.%20Keep%20small%20replies%20on%20the%20existing%20framing%20path.%0A%0AHolding%20the%20packed%20server%20and%20dataset%20fixed%2C%20a%20160.65%20MiB%20uncompressed%20location%20snapshot%20fell%20from%2041%2C126%20fragments%20to%205%2C141%20and%20from%20353%20to%20181%20ms%20for%20full%20localhost%20v2%20receipt.%20With%20default%20Brotli%20the%20change%20was%20916%20%E2%86%92%20887%20ms.%20These%20measurements%20are%20not%20a%20WAN%20or%20concurrent%20slow-reader%20benchmark.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ASame%20logical%20messages%20and%20payload%20bytes.%20Clients%20imposing%20their%20own%20frame-size%20limit%20below%2032%20KiB%20can%20be%20affected.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20this%20changes%20frame%20size%20for%20all%20sufficiently%20large%20messages%2C%20not%20only%20snapshots.%20Review%20downstream%20frame%20limits%20and%20slow-reader%20behavior%20before%20adopting%20it%20as%20a%20default.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-client-api%20--lib%20fragment%0A%60%60%60)

---

# Description of Changes

Transport trial, separate from query planning and row packing: use 32 KiB fragments instead of 4 KiB for encoded WebSocket messages of at least 1 MiB. Keep small replies on the existing framing path.

Holding the packed server and dataset fixed, a 160.65 MiB uncompressed location snapshot fell from 41,126 fragments to 5,141 and from 353 to 181 ms for full localhost v2 receipt. With default Brotli the change was 916 → 887 ms. These measurements are not a WAN or concurrent slow-reader benchmark.

# API and ABI breaking changes

Same logical messages and payload bytes. Clients imposing their own frame-size limit below 32 KiB can be affected.

# Expected complexity level and risk

3/5 — this changes frame size for all sufficiently large messages, not only snapshots. Review downstream frame limits and slow-reader behavior before adopting it as a default.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-client-api --lib fragment
```
