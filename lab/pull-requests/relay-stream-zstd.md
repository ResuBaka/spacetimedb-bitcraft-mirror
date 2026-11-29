**Title:** Experiment: stream negotiated Zstd snapshots

**Branch:** [`experiment/relay-stream-zstd`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/experiment/relay-stream-zstd) · [Review diff](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/compare/c3e864d15026aff1e77c37339ce48ad94e14f5a7...experiment/relay-stream-zstd) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:experiment/relay-stream-zstd?expand=1&title=Experiment%3A%20stream%20negotiated%20Zstd%20snapshots&body=%23%20Description%20of%20Changes%0A%0AThis%20branch%20is%20stacked%20on%20%60perf%2Frelay-stream-snapshots%60.%0A%0ACompress%20scan%20chunks%20on%20the%20socket%20task%20as%20one%20checksummed%20Zstd%20frame%20in%20one%20WebSocket%20message.%20Only%20negotiated%20Zstd%20snapshots%20use%20this%20path.%20The%20encode%20metric%20still%20excludes%20socket-side%20compression%20time%20and%20reports%20pre-compression%20bytes.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20checksums%2C%20message%20termination%20and%20incomplete%20scans%20must%20be%20handled%20across%20chunks.%0A%0A%23%20Testing%0A%0AIn%20the%20relay%20experiment%2C%20all%20287%20public%20tables%20matched%20across%20four%20modes.%20Four%20stalled%20snapshot%20readers%20allowed%20128%20writes%20and%20an%20independent%20read%20to%20complete%3B%20the%20three%20surviving%20readers%20received%20their%20pre-write%20snapshots.)

**Submission order:** After `perf/relay-stream-snapshots`.

---

# Description of Changes

This branch is stacked on `perf/relay-stream-snapshots`.

Compress scan chunks on the socket task as one checksummed Zstd frame in one WebSocket message. Only negotiated Zstd snapshots use this path. The encode metric still excludes socket-side compression time and reports pre-compression bytes.

# API and ABI breaking changes

No client wire-format or database schema change.

# Expected complexity level and risk

4/5 — checksums, message termination and incomplete scans must be handled across chunks.

# Testing

In the relay experiment, all 287 public tables matched across four modes. Four stalled snapshot readers allowed 128 writes and an independent read to complete; the three surviving readers received their pre-write snapshots.
