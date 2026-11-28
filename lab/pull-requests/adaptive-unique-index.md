**Title:** Pack dense neighborhoods in unique u64 B-tree indexes

**Branch:** [`perf/adaptive-unique-index`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/adaptive-unique-index) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/adaptive-unique-index) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/adaptive-unique-index?expand=1&title=Pack%20dense%20neighborhoods%20in%20unique%20u64%20B-tree%20indexes&body=%23%20Description%20of%20Changes%0A%0AAdd%20an%20opt-in%20representation%20for%20empty%20unique%20u64%20B-trees.%20Within%20each%2064-key%20neighborhood%2C%20promote%20eight%20keys%20to%20a%20bitmap%20and%20packed%20pointers%3B%20demote%20at%20three.%20Keep%20sparse%20keys%20in%20an%20ordinary%20tree%20and%20merge%20cursors%20in%20key%20order.%0A%0AFor%20131%2C072%20entries%20at%20eight%20rows%20per%20block%2C%20retained%20index%20memory%20was%202.05%20vs%204.38%20MiB%20in%20ascending%20order.%20At%2064%20rows%20per%20block%20it%20was%201.13%20vs%204.38%20MiB.%20Shuffled%20threshold-crossing%20inserts%20cost%20more%20%28309%20vs%20100%20ns%2Frow%29%3B%20this%20is%20a%20memory%20tradeoff.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0AAdds%20an%20opt-in%20storage%20API.%20Ordinary%20index%20creation%20keeps%20its%20existing%20representation.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A4%2F5%20%E2%80%94%20sparse%2Fpacked%20transitions%2C%20staging%20conflicts%2C%20bounds%20near%20u64%3A%3AMAX%20and%20conversion%20between%20index%20kinds%20need%20coverage.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--lib%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--test%20committed_block_range%0A%60%60%60)

---

# Description of Changes

Add an opt-in representation for empty unique u64 B-trees. Within each 64-key neighborhood, promote eight keys to a bitmap and packed pointers; demote at three. Keep sparse keys in an ordinary tree and merge cursors in key order.

For 131,072 entries at eight rows per block, retained index memory was 2.05 vs 4.38 MiB in ascending order. At 64 rows per block it was 1.13 vs 4.38 MiB. Shuffled threshold-crossing inserts cost more (309 vs 100 ns/row); this is a memory tradeoff.

# API and ABI breaking changes

Adds an opt-in storage API. Ordinary index creation keeps its existing representation.

# Expected complexity level and risk

4/5 — sparse/packed transitions, staging conflicts, bounds near u64::MAX and conversion between index kinds need coverage.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-table --lib
cargo test --locked -p spacetimedb-table --test committed_block_range
```
