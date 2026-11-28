**Title:** Materialize flat scalar rows directly from page offsets

**Branch:** [`perf/scalar-row-materialization`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/scalar-row-materialization) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/scalar-row-materialization) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/scalar-row-materialization?expand=1&title=Materialize%20flat%20scalar%20rows%20directly%20from%20page%20offsets&body=%23%20Description%20of%20Changes%0A%0AConstruct%20an%20owned%20ProductValue%20directly%20for%20a%20flat%20scalar%20row%20using%20declared%20field%20offsets%20and%20little-endian%20reads.%20Preserve%20the%20existing%20serializer%20for%20variable-width%20and%20nested%20layouts.%0A%0AA%20padded%20six-scalar%20fixture%20measured%2043.68%20%E2%86%92%2026.45%20ns%2Fconversion%20over%2012%20alternating%20pairs.%20A%204%20KiB%20string%20control%20measured%2070.19%20vs%2070.41%20ns.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20the%20typed%20reads%20must%20respect%20both%20padding%20and%20the%20declared%20layout.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-table%20--lib%0A%60%60%60)

---

# Description of Changes

Construct an owned ProductValue directly for a flat scalar row using declared field offsets and little-endian reads. Preserve the existing serializer for variable-width and nested layouts.

A padded six-scalar fixture measured 43.68 → 26.45 ns/conversion over 12 alternating pairs. A 4 KiB string control measured 70.19 vs 70.41 ns.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

3/5 — the typed reads must respect both padding and the declared layout.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-table --lib
```
