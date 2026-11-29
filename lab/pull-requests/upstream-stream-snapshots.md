**Title:** Send fixed-width subscriptions as snapshot pages are packed

**Branch:** [`upstream/bsatn-snapshot-series`](https://github.com/ResuBaka/SpacetimeDB/tree/upstream/bsatn-snapshot-series) · [Review diff](https://github.com/ResuBaka/SpacetimeDB/compare/9224db68c8c370cda9430d51540439c6674ef3c3...upstream/bsatn-snapshot-series) · [Open prefilled PR form](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/bsatn-snapshot-series?expand=1&title=Send%20fixed-width%20subscriptions%20as%20snapshot%20pages%20are%20packed&body=%23%20Description%20of%20Changes%0A%0AThis%20branch%20is%20stacked%20on%20%60upstream%2Fresident-snapshot-pages%60.%0A%0ASend%20an%20eligible%20single-table%20initial%20subscription%20as%20fixed-width%20rows%20are%20packed.%20A%20full%20queue%20switches%20the%20scanner%20to%20buffering%20the%20remainder%3B%20the%20socket%20can%20stall%20without%20holding%20the%20read%20transaction.%20Keep%20the%20normal%20response%20envelope%20and%20durability%20barrier.%20Single-set%20batch%20requests%20retain%20the%20batch%20envelope.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Rollback%20safety%20impact%0A%0An%2Fa%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20FIFO%20delivery%2C%20durability%20and%20slow%20readers%20interact%20with%20transaction%20lifetime.%0A%0A%23%20Testing%0A%0AAdded%20four%20tests%3A%0A-%20Streamed%20headers%20and%20rows%20match%20canonical%20SubscribeApplied%20bytes%20for%20a%20namespaced%20table.%0A-%20Saturation%20buffers%20the%20remainder%20even%20if%20the%20receiver%20catches%20up.%0A-%20Packed%20snapshot%20frames%20preserve%20bytes%2C%20boundaries%20and%20flags.%0A-%20Interior%20frames%20retain%20the%20original%20row%20buffer%20until%20the%20last%20owner%20drops%20it.)

**Submission order:** After `upstream/resident-snapshot-pages`.

---

# Description of Changes

This branch is stacked on `upstream/resident-snapshot-pages`.

Send an eligible single-table initial subscription as fixed-width rows are packed. A full queue switches the scanner to buffering the remainder; the socket can stall without holding the read transaction. Keep the normal response envelope and durability barrier. Single-set batch requests retain the batch envelope.

# API and ABI breaking changes

No client wire-format or database schema change.

# Rollback safety impact

n/a

# Expected complexity level and risk

4/5 — FIFO delivery, durability and slow readers interact with transaction lifetime.

# Testing

Added four tests:
- Streamed headers and rows match canonical SubscribeApplied bytes for a namespaced table.
- Saturation buffers the remainder even if the receiver catches up.
- Packed snapshot frames preserve bytes, boundaries and flags.
- Interior frames retain the original row buffer until the last owner drops it.
