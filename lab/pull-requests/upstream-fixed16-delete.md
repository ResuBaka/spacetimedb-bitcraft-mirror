**Title:** Use compact fixed16 B-tree keys and single-lookup deletes

**Branch:** [`upstream/fixed16-delete-addon`](https://github.com/ResuBaka/SpacetimeDB/tree/upstream/fixed16-delete-addon) · [Review diff](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/fixed16-delete-addon) · [Open prefilled PR form](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/fixed16-delete-addon?expand=1&title=Use%20compact%20fixed16%20B-tree%20keys%20and%20single-lookup%20deletes&body=%23%20Description%20of%20Changes%0A%0AThis%20comparison%20includes%20both%20prerequisite%20proposals%20%28fixed16%20index%20keys%20and%20the%20occupied-entry%20delete%20helper%29%2C%20followed%20by%20the%20one-line%20change%20using%20that%20helper%20for%20nonunique%20fixed16%20deletes.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Rollback%20safety%20impact%0A%0An%2Fa%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20full%20and%20partial%20key%20bounds%2C%20posting%20removal%20and%20uniqueness%20must%20stay%20consistent.%0A%0A%23%20Testing%0A%0AThe%20ten%20focused%20table-index%20tests%20passed%20on%20this%20stack%2C%20including%20fixed16%20point%2Fprefix%20bounds%20and%20insert%2Fdelete%20behavior.)

**Submission order:** Includes both index prerequisites.

---

# Description of Changes

This comparison includes both prerequisite proposals (fixed16 index keys and the occupied-entry delete helper), followed by the one-line change using that helper for nonunique fixed16 deletes.

# API and ABI breaking changes

No client wire-format or database schema change.

# Rollback safety impact

n/a

# Expected complexity level and risk

3/5 — full and partial key bounds, posting removal and uniqueness must stay consistent.

# Testing

The ten focused table-index tests passed on this stack, including fixed16 point/prefix bounds and insert/delete behavior.
