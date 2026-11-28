**Title:** Opt mirror tables into adaptive unique indexes before seeding

**Branch:** [`perf/mirror-adaptive-indexes`](https://github.com/ResuBaka/spacetimedb-bitcraft-mirror/tree/perf/mirror-adaptive-indexes) · [Review diff](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/mirror-adaptive-indexes) · [Open prefilled PR form](https://github.com/ekscrypto/spacetimedb-bitcraft-mirror/compare/bitcraft-mirror-v2...ResuBaka:spacetimedb-bitcraft-mirror:perf/mirror-adaptive-indexes?expand=1&title=Opt%20mirror%20tables%20into%20adaptive%20unique%20indexes%20before%20seeding&body=%23%20Description%20of%20Changes%0A%0ADepends%20on%20%60perf%2Fadaptive-unique-index%60%20%28submit%20after%20that%20change%20merges%29.%0A%0ADuring%20public-mirror%20bootstrap%2C%20opt%20empty%20committed%20unique%20u64%20B-trees%20into%20adaptive%20storage%20when%20%60STDB_LAB_ENTITY_BLOCKS%3D1%60.%20Selection%20is%20based%20on%20index%20eligibility%2C%20not%20table%20names.%20Staging%20indexes%20remain%20ordinary.%0A%0ATwo%20same-feed%20mirror%20pairs%20saved%20another%2059%E2%80%9360%20MiB%20of%20allocated%20heap%20compared%20with%20a%20fixed-block%20two-table%20policy.%20Adaptive-on%2C%20adaptive-off%20and%20stock%20agreed%20on%2013%2C557%2C496%20full%20rows%20across%20287%20tables%20after%20writes.%20CPU%20results%20were%20mixed.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0AAdds%20an%20opt-in%20environment%20variable%3B%20no%20schema%20migration%20or%20wire%20change.%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A2%2F5%20%E2%80%94%20applies%20at%20table%20creation%20before%20seeding%2C%20behind%20an%20explicit%20opt-in.%0A%0A%23%20Testing%0A%0APassed%20on%20this%20branch%3A%0A%0A%60%60%60sh%0Acargo%20check%20--locked%20-p%20spacetimedb-core%20--lib%0A%60%60%60)

---

# Description of Changes

Depends on `perf/adaptive-unique-index` (submit after that change merges).

During public-mirror bootstrap, opt empty committed unique u64 B-trees into adaptive storage when `STDB_LAB_ENTITY_BLOCKS=1`. Selection is based on index eligibility, not table names. Staging indexes remain ordinary.

Two same-feed mirror pairs saved another 59–60 MiB of allocated heap compared with a fixed-block two-table policy. Adaptive-on, adaptive-off and stock agreed on 13,557,496 full rows across 287 tables after writes. CPU results were mixed.

# API and ABI breaking changes

Adds an opt-in environment variable; no schema migration or wire change.

# Expected complexity level and risk

2/5 — applies at table creation before seeding, behind an explicit opt-in.

# Testing

Passed on this branch:

```sh
cargo check --locked -p spacetimedb-core --lib
```
