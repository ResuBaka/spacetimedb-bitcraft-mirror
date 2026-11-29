**Title:** Reuse the committed unique-key probe during insert validation

**Branch:** [`perf/relay-unique-insert`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/relay-unique-insert) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/relay-unique-insert) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/relay-unique-insert?expand=1&title=Reuse%20the%20committed%20unique-key%20probe%20during%20insert%20validation&body=%23%20Description%20of%20Changes%0A%0AReuse%20the%20committed%20unique-index%20probe%20during%20insert%20validation.%20When%20a%20staged%20delete%20permits%20a%20replacement%2C%20still%20check%20the%20other%20unique%20constraints.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20a%20deleted%20key%20must%20not%20mask%20another%20constraint.%0A%0A%23%20Testing%0A%0AA%20replacement%20reusing%20a%20deleted%20unique%20key%20is%20rejected%20when%20its%20second%20unique%20key%20conflicts.)

**Submission order:** Rebased replacement for the earlier unique-insert proposal.

---

# Description of Changes

Reuse the committed unique-index probe during insert validation. When a staged delete permits a replacement, still check the other unique constraints.

# API and ABI breaking changes

No client wire-format or database schema change.

# Expected complexity level and risk

3/5 — a deleted key must not mask another constraint.

# Testing

A replacement reusing a deleted unique key is rejected when its second unique key conflicts.
