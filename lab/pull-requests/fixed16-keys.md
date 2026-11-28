**Title:** Store fixed-width 16-byte composite B-tree keys without a length byte

**Branch:** [`perf/fixed16-keys`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/fixed16-keys) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/fixed16-keys) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/fixed16-keys?expand=1&title=Store%20fixed-width%2016-byte%20composite%20B-tree%20keys%20without%20a%20length%20byte&body=%23%20Description%20of%20Changes%0A%0AStore%20exactly%2016%20bytes%20for%20eligible%20scalar-product%20B-tree%20keys%20instead%20of%20rounding%20a%20length-prefixed%20key%20up%20to%2032%20bytes.%20Preserve%20slice%20comparisons%20for%20partial%20bounds%20and%20retain%20the%20generic%20representation%20for%20other%20layouts.%0A%0AThe%20location%20%60%28x%2C%20z%2C%20chunk_index%29%60%20index%20has%20millions%20of%20matching%20keys.%20In%20three%20paired%20runs%2C%20this%20change%20together%20with%20empty-row-slice%20reuse%20saved%20about%2095%20MiB%20of%20allocated%20heap%3B%20that%20process-level%20result%20is%20for%20both%20changes%2C%20not%20an%20isolated%20attribution.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20only%20provably%20fixed%20encodings%20qualify%3B%20points%2C%20prefix%20bounds%20and%20uniqueness%20must%20compare%20just%20as%20before.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--lib%0A%60%60%60)

---

# Description of Changes

Store exactly 16 bytes for eligible scalar-product B-tree keys instead of rounding a length-prefixed key up to 32 bytes. Preserve slice comparisons for partial bounds and retain the generic representation for other layouts.

The location `(x, z, chunk_index)` index has millions of matching keys. In three paired runs, this change together with empty-row-slice reuse saved about 95 MiB of allocated heap; that process-level result is for both changes, not an isolated attribution.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — only provably fixed encodings qualify; points, prefix bounds and uniqueness must compare just as before.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-table --lib
```
