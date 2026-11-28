**Title:** Format integer Prometheus labels with itoa

**Branch:** [`perf/integer-metric-labels`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/integer-metric-labels) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/integer-metric-labels) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/integer-metric-labels?expand=1&title=Format%20integer%20Prometheus%20labels%20with%20itoa&body=%23%20Description%20of%20Changes%0A%0AUse%20itoa%20and%20a%20stack%20buffer%20for%20decimal%20integer%20Prometheus%20labels%20rather%20than%20fmt%3A%3AWrite.%20Preserve%20label%20strings%20and%20the%20metric%20registry%20lookup%20behavior.%0A%0AOver%2012%20alternating%20pairs%2C%20formatting%20a%20u32%20label%20fell%20from%2015.36%20to%206.32%20ns.%20Formatting%2C%20resolving%20and%20incrementing%20a%20three-label%20counter%20fell%20from%2054.31%20to%2040.87%20ns.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20API%2C%20wire%20format%20or%20schema%20changes.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A1%2F5%20%E2%80%94%20a%20formatting%20implementation%20change%20with%20no%20metric%20renaming.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20test%20--locked%20-p%20spacetimedb-metrics%20--lib%0A%60%60%60)

---

# Description of Changes

Use itoa and a stack buffer for decimal integer Prometheus labels rather than fmt::Write. Preserve label strings and the metric registry lookup behavior.

Over 12 alternating pairs, formatting a u32 label fell from 15.36 to 6.32 ns. Formatting, resolving and incrementing a three-label counter fell from 54.31 to 40.87 ns.

# API and ABI breaking changes

No client API, wire format or schema changes.

# Expected complexity level and risk

1/5 — a formatting implementation change with no metric renaming.

# Testing

Passed on this branch:

```sh
cargo test --locked -p spacetimedb-metrics --lib
```
