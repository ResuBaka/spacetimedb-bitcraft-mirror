**Title:** Reuse the occupied B-tree entry for fixed16 deletes

**Branch:** [`perf/relay-fixed16-delete`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/relay-fixed16-delete) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/relay-fixed16-delete) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/relay-fixed16-delete?expand=1&title=Reuse%20the%20occupied%20B-tree%20entry%20for%20fixed16%20deletes&body=%23%20Description%20of%20Changes%0A%0ARoute%20a%20nonunique%20fixed16%20delete%20through%20the%20same%20copy-key%20path%20used%20for%20other%20fixed-width%20indexes.%20Removing%20the%20last%20posting%20no%20longer%20needs%20a%20second%20tree%20lookup.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A2%2F5%20%E2%80%94%20deleting%20one%20posting%20must%20preserve%20other%20rows%20sharing%20that%20key.%0A%0A%23%20Testing%0A%0AThe%20table-index%20suite%20exercised%20nonunique%20postings%2C%20insertion%20and%20deletion%20in%20the%20combined%20relay%20tree.)

**Submission order:** Independent.

---

# Description of Changes

Route a nonunique fixed16 delete through the same copy-key path used for other fixed-width indexes. Removing the last posting no longer needs a second tree lookup.

# API and ABI breaking changes

No client wire-format or database schema change.

# Expected complexity level and risk

2/5 — deleting one posting must preserve other rows sharing that key.

# Testing

The table-index suite exercised nonunique postings, insertion and deletion in the combined relay tree.
