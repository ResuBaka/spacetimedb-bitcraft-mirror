**Title:** Experiment: compress streamed subscription snapshots with Zstd

**Branch:** [`upstream/experimental-stream-zstd`](https://github.com/ResuBaka/SpacetimeDB/tree/upstream/experimental-stream-zstd) · [Review diff](https://github.com/ResuBaka/SpacetimeDB/compare/90da482d91b8e758d7b6387edfc84599e63b1ba7...upstream/experimental-stream-zstd) · [Open prefilled PR form](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/experimental-stream-zstd?expand=1&title=Experiment%3A%20compress%20streamed%20subscription%20snapshots%20with%20Zstd&body=%23%20Description%20of%20Changes%0A%0AThis%20branch%20is%20stacked%20on%20%60upstream%2Fbsatn-snapshot-series%60.%0A%0ACompress%20scan%20chunks%20on%20the%20socket%20task%20as%20one%20checksummed%20Zstd%20frame%20in%20one%20WebSocket%20message.%20Only%20negotiated%20Zstd%20snapshots%20use%20this%20path.%20The%20encode%20metric%20still%20excludes%20socket-side%20compression%20time%20and%20reports%20pre-compression%20bytes.%20Depends%20on%20the%20protocol%20negotiation%20proposed%20in%20%236634.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%20Requires%20client%20and%20server%20support%20for%20the%20negotiated%20Zstd%20codec.%0A%0A%23%20Rollback%20safety%20impact%0A%0An%2Fa%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20preserve%20message%20boundaries%20and%20checksum%20validation%20across%20fragments.%0A%0A%23%20Testing%0A%0AIn%20the%20relay%20experiment%2C%20all%20287%20public%20tables%20matched%20across%20four%20modes.%20Four%20stalled%20snapshot%20readers%20allowed%20128%20writes%20and%20an%20independent%20read%20to%20complete%3B%20the%20three%20surviving%20readers%20received%20their%20pre-write%20snapshots.%20On%20the%20upstream%20port%2C%20server-produced%20frames%20decoded%20in%20the%20Rust%20SDK%20and%20truncated%20or%20corrupt%20frames%20were%20rejected.)

**Submission order:** After `upstream/bsatn-snapshot-series` and [#6634](https://github.com/clockworklabs/SpacetimeDB/pull/6634).

---

# Description of Changes

This branch is stacked on `upstream/bsatn-snapshot-series`.

Compress scan chunks on the socket task as one checksummed Zstd frame in one WebSocket message. Only negotiated Zstd snapshots use this path. The encode metric still excludes socket-side compression time and reports pre-compression bytes. Depends on the protocol negotiation proposed in #6634.

# API and ABI breaking changes

No client wire-format or database schema change. Requires client and server support for the negotiated Zstd codec.

# Rollback safety impact

n/a

# Expected complexity level and risk

4/5 — preserve message boundaries and checksum validation across fragments.

# Testing

In the relay experiment, all 287 public tables matched across four modes. Four stalled snapshot readers allowed 128 writes and an independent read to complete; the three surviving readers received their pre-write snapshots. On the upstream port, server-produced frames decoded in the Rust SDK and truncated or corrupt frames were rejected.
