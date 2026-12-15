# JavaScript Intl packer

Experimental K interface for js/intl-pack. K entries use the jp_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| PackFilter, Default, locales, calendars | borrowed length-prefixed UTF-8 lists and separate presence flags | Caller owns inputs, absent means unrestricted |
| pack_base | pack with base data | K expands locales, selects calendar groups, interns payloads and writes ordered EXICU02 |
| pack_collator | pack with collation data | Same K builder with distinct marker set and no calendar filter |

Immutable CLDR records belong to the packer. Temporary indexes die at return. Publish caller bytes only on success. A rejected locale reports its index and parse error.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for alternating release pairs with matched answers and process peak RSS. Discard all unpublished state on a trap. Oracle and adapter are scaffolding (initially zero lines).
