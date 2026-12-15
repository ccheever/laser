# Session archive

This group owns session/src/abandoned.rs, including its crate-visible methods.
The six embedded tests stay Rust. Exact3 LLP 1194 D3.2 sets the retention
bounds. The pinned implementation uses probabilistic retirement filters.

| Rust interface | K counterpart | State and lifetime |
|---|---|---|
| RAM_CAP, DISK_CAP_BYTES | SES_ARCHIVE_RAM, SES_ARCHIVE_DISK | K defaults of 1024 records and 16 MiB |
| Abandoned { capability, why }, Clone | SesAbandoned with SesCapability and Requested pool references | The resident supplies owned payloads. K assigns slots and decides release on replacement, eviction or close. |
| AbandonedLookup, Eq, PartialEq, Debug | SesResult with tags Found 0, Expired 1, SpillUnreadable 2, NotFound 3 | K publishes a payload reference or the expiry certainty, query and cap. The consumer copies a found value before releasing scratch. Rust derives belong to the test interface. |
| AbandonedStore, Default, new | ses_archive_new | One exclusive store per session. K initializes and partitions caller storage, clamps capacities and owns all indices. |
| insert | ses_archive_put | K orders by insertion, retires the oldest pair, retains holder evidence and starts a spill. |
| has_ram_ticket, get_ram | ses_archive_has_ram_ticket, ses_archive_get_ram | Borrow a live slot until the next mutation. |
| is_evicted_holder, test is_abandoned_holder | ses_archive_is_evicted_holder, ses_archive_is_abandoned_holder | K tests the full key with no disk access. |
| lookup_why, has_reference | ses_archive_find, ses_archive_has_reference | K selects RAM first, scans complete segments in age order, separates exact proof from uncertain expiry and I/O loss. |
| test ram_len, disk_bytes, expired_count | ses_archive_ram_len, ses_archive_disk_bytes, ses_archive_expired_count | K counts only published rows and bytes. |
| SpillHandle drop | ses_archive_close | K schedules cleanup. The host holds descriptors and performs requested OS calls. |

Use the parent PLAN.md for shared types and join order. Run ./check.sh
with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE and the compiler and Exact3 pins from the port environment.
The interface above is the target. See coverage.csv for current evidence.

The named baseline is six holder probes per capability on a deterministic
stream. Compare equal checksums and optimized elapsed times in alternating
order. Report paired samples and memory without a shipping decision.
