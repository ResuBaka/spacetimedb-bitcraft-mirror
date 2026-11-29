# Relay review branches and SpacetimeDB patches

**Relay base:** [bitcraft-mirror-v2 at 6619b8540](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/commit/6619b85405b49f4a47188d704e647f697aa687a0). **SpacetimeDB base:** [master at cc291d421](https://github.com/clockworklabs/SpacetimeDB/commit/cc291d421b232b355b945ba2f8e107d68a6eac71). Review heads are published on the contributor forks; the combined integration branches remain local. See the [prefilled PR forms](../../pull-requests/README.md) for submission order. Nothing has been deployed.

## Relay: which branches to submit

Use the middle column as the PR base while stacked reviews are open. The two integration branches are for testing the combined trees.

| Head branch | Review against | Tip | Change |
|---|---|---|---|
| `perf/relay-bulk-bsatn` | `bitcraft-mirror-v2` | `e6e34cfd8` | Bulk primitive slices and derived fixed-field groups; preserve scalar BSATN bytes. |
| `perf/relay-mirror-decode` | `perf/relay-bulk-bsatn` | `6ed31cf9c` | Parse compressed mirror responses through a reader after WebSocket message receipt. Includes opt-in seed timing. |
| `perf/relay-stream-snapshots` | `perf/relay-bulk-bsatn` | `c3e864d15` | Two commits: read-only page packing, then ordered nonblocking snapshot delivery and segmented sending of large packed subscriptions. |
| `perf/relay-unique-insert` | `bitcraft-mirror-v2` | `508853b8b` | Reuse the unique-key probe. Includes the deleted-key/second-constraint regression test. |
| `perf/relay-fixed16-delete` | `bitcraft-mirror-v2` | `0633f30dc` | Reuse the occupied B-tree entry when deleting a fixed16 posting. |
| `experiment/relay-stream-zstd` | `perf/relay-stream-snapshots` | `b9e02e1ef` | Optional: compress scan chunks on the socket task as one checksummed Zstd frame. |

**Combined relay trees:** `integration/relay-snapshots-stable` (`b532ae9b8`) contains all five nonexperimental heads. `integration/relay-snapshot-series` (`929882141`) also includes the Zstd experiment. The stable tree retains the existing whole-message compressed sender. The stock mirror receiver does **not** start decoding incomplete WebSocket messages; the fragment-wise receiver used in the lab matrix is a benchmark client.

## SpacetimeDB: apply and review

The [main series](main/) is ordered and self-contained against upstream master at the revision above. To review the deep-core changes separately, the three local upstream heads end at the corresponding patch:

1. `upstream/bulk-bsatn` (`3777079b1`): codec, derive and wire-compatibility tests.
2. `upstream/resident-snapshot-pages` (`9224db68c`): export live fixed-width pages and the read transaction's visible offset. The upstream port bypasses direct packing for **evictable** storage; page faults still go through upstream's ordinary scan.
3. `upstream/bsatn-snapshot-series` (`48a8af8e3`): stream a single eligible v2/v3 initial subscription. Filters, joins and batch requests retain their ordinary response path. The upstream header test checks a namespaced table. Row limits are evaluated before streaming; socket backpressure never waits inside the read transaction.

For example, from a clean upstream checkout at `cc291d421`, with `packet` set to the absolute path of this directory:

```sh
git switch -c review/snapshot-series cc291d421b232b355b945ba2f8e107d68a6eac71
git am -S "$packet"/main/*.patch
cargo test --locked -p spacetimedb-core -p spacetimedb-client-api -p spacetimedb-table -p spacetimedb-sats --lib --test bsatn_bulk
```

**Optional [Zstd series](experimental-zstd/):** `upstream/experimental-stream-zstd` (`4723cf1af`), based on the complete main series. The first patch ports the relay's opt-in negotiation, server codec and Rust SDK support to upstream; unchanged clients continue to negotiate their previous codecs. The second patch is the streaming experiment. Existing encode metrics report the pre-compression length and exclude on-socket compression time for that path; they must not be used for compressed bandwidth or CPU measurements.

```sh
git am -S "$packet"/experimental-zstd/*.patch
cargo test --locked -p spacetimedb-client-api -p spacetimedb-client-api-messages -p spacetimedb-sdk --lib
```

**Index patches are separate from snapshots.** The unique-insert change already has an [independent upstream diff](../upstream/0007-reuse-unique-probe-on-insert.patch). The [fixed16 delete add-on](fixed16-addon/) is one line and needs the earlier [integer-delete helper](../upstream/0005-avoid-second-integer-btree-delete-lookup.patch) and [fixed16 index](../upstream/0017-store-fixed-16-byte-btree-keys.patch), neither present in upstream master. Apply those two with `git apply` and commit them before using `git am -S "$packet"/fixed16-addon/*.patch`. The add-on is also the tip commit of `upstream/fixed16-delete-addon`; its parent combines the two older proposals for validation. No public-mirror crate exists in upstream.

## Verification

- The main, optional Zstd and fixed16 patches were applied with `git am` in a clean disposable checkout at their documented bases. Each resulting Git tree matched its source branch exactly. The older unique-insert diff passed an independent apply check.
- Both combined relay trees: **426 passed, one ignored** apiece in core, client API, table, SATS, public mirror client and the bulk-BSATN integration suite. Independently rebuilding the merged tree from the original lab source changes and the new relay base produced the exact stable tree. The focused datastore regression additionally passed with `cargo test --locked -p spacetimedb-datastore --features test --lib deleted_unique_key_does_not_mask_second_constraint`.
- Upstream main: **534 passed, one ignored**, in core, client API, table, SATS and the bulk-BSATN integration suite. Includes the resident/evictable page distinction, canonical snapshot bytes and buffer lifetime across disconnect.
- Optional upstream Zstd series: **115 passed** across client API, protocol messages and Rust SDK, including server-produced frames, portable decoding, truncation and corruption. Browser SDK `cargo check` and Clippy passed for `wasm32-unknown-unknown`. The fixed16 add-on passed all **10** focused table-index tests on its prerequisite stack.
- The earlier relay lab matrix matched 2,296 catalog and 2,080 repeated workload replies; a 1,600-transaction replay matched 765 updates across 38 handles. On localhost, the full location subscription's median first payload went from 408 ms to 2.5 ms, and BSATN ready from 541 ms to 394 ms (prototype sender) or 267 ms (fragment-wise test receiver). Those measurements were made on the lab builds, not on the upstream port. Uncompressed was faster to completion on localhost.
- All branch commits are SSH signed. The signing key was verified locally and is registered as a GitHub signing key. GitHub's **Verified** badge can only be confirmed after publication; upstream requires verified commits for merge. Using the branches preserves the original signatures; `git am -S` signs newly applied commits with the recipient's configured key.
