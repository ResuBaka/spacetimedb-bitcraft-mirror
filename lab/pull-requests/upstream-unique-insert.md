**Title:** Reuse the committed unique-key probe during insert validation

**Branch:** [`upstream/reuse-unique-insert`](https://github.com/ResuBaka/SpacetimeDB/tree/upstream/reuse-unique-insert) · [Review diff](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/reuse-unique-insert) · [Open prefilled PR form](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/reuse-unique-insert?expand=1&title=Reuse%20the%20committed%20unique-key%20probe%20during%20insert%20validation&body=%23%20Description%20of%20Changes%0A%0AReuse%20the%20committed%20unique-index%20probe%20during%20insert%20validation.%20When%20a%20staged%20delete%20permits%20a%20replacement%2C%20still%20check%20the%20other%20unique%20constraints.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Rollback%20safety%20impact%0A%0An%2Fa%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20replacement%20must%20still%20check%20every%20remaining%20unique%20constraint.%0A%0A%23%20Testing%0A%0AAdded%20one%20datastore%20test%3A%0A-%20Reusing%20a%20deleted%20unique%20key%20does%20not%20mask%20a%20conflict%20on%20a%20second%20unique%20key.)

**Submission order:** Independent.

---

# Description of Changes

Reuse the committed unique-index probe during insert validation. When a staged delete permits a replacement, still check the other unique constraints.

# API and ABI breaking changes

No client wire-format or database schema change.

# Rollback safety impact

n/a

# Expected complexity level and risk

3/5 — replacement must still check every remaining unique constraint.

# Testing

Added one datastore test:
- Reusing a deleted unique key does not mask a conflict on a second unique key.
