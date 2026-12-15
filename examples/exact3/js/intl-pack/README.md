# JavaScript Intl packer

Experimental K interface for js/intl-pack. K entries use the jp_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| PackFilter, Default, locales, calendars | borrowed length-prefixed UTF-8 lists and separate presence flags | Caller owns inputs, absent means unrestricted |
| pack_base | pack with base data | K expands locales, selects calendar groups, interns payloads and writes ordered EXICU02 |
| pack_collator | pack with collation data | Same K builder with distinct marker set and no calendar filter |

Immutable CLDR records belong to the packer. Temporary indexes die at return. Publish caller bytes only on success. A rejected locale reports its index and parse error.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for alternating release pairs with matched answers and process peak RSS. Discard all unpublished state on a trap. Oracle and adapter are scaffolding (109 vector lines plus 108 native comparison lines and 34 benchmark lines. The adapter has 47 Rust lines and the offline provider export has 43 Rust lines).

jp_add extends a caller-owned locale bitmap. jp_calendar returns a calendar bit. jp_build uses the supplied filter, with all=true for an absent locale list. The adapter supplies the root, combines calendar bits and converts errors to strings. Inputs to the native Rust surface are str. Invalid BCP 47 extensions and variants remain a partial port. jp_build uses 80 KiB of local ID arrays and returns zero for short storage. The integration uses a 2 MiB caller buffer. Run from this checkout with ../api/oracle/check.py available.

The K data files contain ICU4X 2.4 provider records from the pinned dependencies. oracle/freeze.py and oracle/data.py document the one-time export. The normal build needs neither exporter. Each dictionary entry is an individual serialized provider value. See research.md for limitations.
