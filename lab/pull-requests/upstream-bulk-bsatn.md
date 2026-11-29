**Title:** Encode and decode primitive BSATN blocks in bulk

**Branch:** [`upstream/bulk-bsatn`](https://github.com/ResuBaka/SpacetimeDB/tree/upstream/bulk-bsatn) · [Review diff](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/bulk-bsatn) · [Open prefilled PR form](https://github.com/clockworklabs/SpacetimeDB/compare/master...ResuBaka:SpacetimeDB:upstream/bulk-bsatn?expand=1&title=Encode%20and%20decode%20primitive%20BSATN%20blocks%20in%20bulk&body=%23%20Description%20of%20Changes%0A%0AEncode%20numeric%20slices%20and%20groups%20of%20fixed-width%20fields%20in%20bulk.%20Use%20scalar%20serialization%20where%20the%20wire%20layout%20is%20not%20known.%0A%0A%23%20API%20and%20ABI%20breaking%20changes%0A%0ANo%20client%20wire-format%20or%20database%20schema%20change.%0A%0A%23%20Rollback%20safety%20impact%0A%0An%2Fa%0A%0A%23%20Expected%20complexity%20level%20and%20risk%0A%0A3%2F5%20%E2%80%94%20derived%20codecs%20must%20agree%20with%20scalar%20encoding%20at%20every%20field%20boundary.%0A%0A%23%20Testing%0A%0AAdded%20ten%20BSATN%20tests%3A%0A-%20Numeric%20arrays%20match%20the%20scalar%20wire%20format.%0A-%20Nested%20products%20preserve%20field%20order%20at%20unaligned%20offsets.%0A-%20Ordinary%20products%20and%20sums%20keep%20scalar%20encoding.%0A-%20Primitive%20names%20do%20not%20imply%20a%20fixed%20wire%20layout.%0A-%20Rows%20use%20wire%20width%20rather%20than%20Rust%20stride.%0A-%20An%20unfinished%20row%20batch%20is%20not%20published.%0A-%20Size%20hints%20avoid%20scanning%20long%20variable-width%20lists.%0A-%20Packed%20arrays%20retain%20their%20JSON%20representation.%0A-%20Capacity%20hints%20are%20advisory.%0A-%20Oversized%20counts%20fail%20before%20writing%20a%20length%20prefix.)

**Submission order:** Independent.

---

# Description of Changes

Encode numeric slices and groups of fixed-width fields in bulk. Use scalar serialization where the wire layout is not known.

# API and ABI breaking changes

No client wire-format or database schema change.

# Rollback safety impact

n/a

# Expected complexity level and risk

3/5 — derived codecs must agree with scalar encoding at every field boundary.

# Testing

Added ten BSATN tests:
- Numeric arrays match the scalar wire format.
- Nested products preserve field order at unaligned offsets.
- Ordinary products and sums keep scalar encoding.
- Primitive names do not imply a fixed wire layout.
- Rows use wire width rather than Rust stride.
- An unfinished row batch is not published.
- Size hints avoid scanning long variable-width lists.
- Packed arrays retain their JSON representation.
- Capacity hints are advisory.
- Oversized counts fail before writing a length prefix.
