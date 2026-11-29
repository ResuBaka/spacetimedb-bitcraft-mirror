**Title:** Expose fixed-width rows from always-resident snapshot pages

**Branch:** [`upstream/resident-snapshot-pages`](https://github.com/ResuBaka/SpacetimeDB/tree/upstream/resident-snapshot-pages) · [Review diff](https://github.com/ResuBaka/SpacetimeDB/compare/3777079b1b12b1a3977dc4e9167b6bc37c09537c...upstream/resident-snapshot-pages) · [Open prefilled PR form](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/resident-snapshot-pages?expand=1&title=Expose%20fixed-width%20rows%20from%20always-resident%20snapshot%20pages&body=%23%20Description%20of%20Changes%0A%0AThis%20branch%20is%20stacked%20on%20%60upstream%2Fbulk-bsatn%60.%0A%0AExpose%20live%20rows%20in%20page%20and%20slot%20order%20and%20the%20transaction%20offset%20visible%20to%20the%20reader.%20Evictable%20storage%20retains%20its%20fault-aware%20scan.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Rollback%20safety%20impact%0A%0An%2Fa%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20packing%20must%20skip%20padding%20and%20deleted%20slots%20without%20bypassing%20tiered%20storage.%0A%0A%23%20Testing%0A%0AAdded%20two%20table%20tests%3A%0A-%20Packed%20pages%20skip%20padding%20and%20deleted%20slots.%0A-%20Evictable%20tables%20retain%20their%20fault-aware%20scan.)

**Submission order:** After `upstream/bulk-bsatn`.

---

# Description of Changes

This branch is stacked on `upstream/bulk-bsatn`.

Expose live rows in page and slot order and the transaction offset visible to the reader. Evictable storage retains its fault-aware scan.

# API and ABI breaking changes

No client wire-format or database schema change.

# Rollback safety impact

n/a

# Expected complexity level and risk

3/5 — packing must skip padding and deleted slots without bypassing tiered storage.

# Testing

Added two table tests:
- Packed pages skip padding and deleted slots.
- Evictable tables retain their fault-aware scan.
