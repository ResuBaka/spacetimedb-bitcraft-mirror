**Title:** Stream uncompressed subscriptions as snapshot pages are packed

**Branch:** [`perf/relay-stream-snapshots`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/relay-stream-snapshots) · [Review diff](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/compare/e6e34cfd81120964108fa589fd460307183ed3e4...perf/relay-stream-snapshots) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/relay-stream-snapshots?expand=1&title=Stream%20uncompressed%20subscriptions%20as%20snapshot%20pages%20are%20packed&body=%23%20Description%20of%20Changes%0A%0AThis%20branch%20is%20stacked%20on%20%60perf%2Frelay-bulk-bsatn%60.%0A%0ASend%20an%20eligible%20single-table%20initial%20subscription%20as%20fixed-width%20rows%20are%20packed.%20A%20full%20queue%20switches%20the%20scanner%20to%20buffering%20the%20remainder%3B%20the%20socket%20can%20stall%20without%20holding%20the%20read%20transaction.%20Keep%20the%20normal%20response%20envelope%20and%20durability%20barrier.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20scan%20order%2C%20transaction%20release%20and%20disconnects%20interact%20with%20socket%20backpressure.%0A%0A%23%20Testing%0A%0AThe%20relay%20tests%20compared%20packed%20frames%20with%20canonical%20BSATN%2C%20checked%20buffer%20lifetime%20after%20disconnect%20and%20exercised%20queue%20saturation.)

**Submission order:** After `perf/relay-bulk-bsatn`.

---

# Description of Changes

This branch is stacked on `perf/relay-bulk-bsatn`.

Send an eligible single-table initial subscription as fixed-width rows are packed. A full queue switches the scanner to buffering the remainder; the socket can stall without holding the read transaction. Keep the normal response envelope and durability barrier.

# API and ABI breaking changes

No client wire-format or database schema change.

# Expected complexity level and risk

4/5 — scan order, transaction release and disconnects interact with socket backpressure.

# Testing

The relay tests compared packed frames with canonical BSATN, checked buffer lifetime after disconnect and exercised queue saturation.
