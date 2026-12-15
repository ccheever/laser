# Engine cost in Laser K

Experimental port of exact-engine-cost at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The table specifies the interface. See coverage.csv and evidence.json for progress.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| Font, Platform::measure, StyledPlatform::measure | ec_font | Stateless. Borrow UTF-8 runs synchronously and publish three f32 results. The first run supplies size. |
| counter::Cost, instructions, ns, Default, Clone | EcCost | Two u64 values copied by value. |
| counter::marked, measured, reexported Cost | ec_counter, ec_marked | K checks readings and bills one closure. The host supplies process readings, clock and closure. |
| BLOCKED | EC_BLOCKED | Immutable phase text. |
| Sample, Default, Clone | EcSample | One result per drive. K controls what is recorded. The Rust interface owns returned vectors and opaque scene objects. |
| Sample.blocked, publications, frames, phases, bytes, body_bytes, changed, revisions | ec_batch, ec_present, ec_phase | Publish counts after applying a revision, take again when blocked, capture a frame after acknowledgement. Temporary setup samples expire at settle. |
| Sample.reads, writes, read_names, write_names, texts, url | ec_finish | Transfer ordered turn names and final snapshot text and URL to the result. |
| Sample::cost, median, summary | ec_cost, ec_median, ec_summary | K owns accumulators and order statistics. The caller lends phase rows and receives the summary. |
| run, run_with | ec_run | K selects setup, turn, phase boundaries, replies, draining and final collection. Engine owns tickets and revisions, Snapshot owns applied state. |
| same | ec_same | Compare published frames, texts and URL, ignoring costs. |
| ceiling, law, RATIO_NOISE, calibration | ec_ceiling, ec_law, EC_NOISE, ec_calibration | K returns an ordered refusal or success. |
| rows_plan, rows_run | ec_rows_plan, ec_rows_run | Fixed Rows contract fixture and drive. K selects refresh body and checks text and publication witnesses. |
| rows::positioned_press_laws (test) | ec_position, ec_minimum, ec_ratio | K selects position, best readings and comparisons. |
| resident::WIRED, Resident, GlobalAlloc::{alloc,dealloc,realloc}, asked, waiting | ec_resident, ec_asked, ec_waiting | One pool per resident. K manages classes, slab cursors, free heads and high water mark. Host provides lock, raw memory access, allocation, wiring and copying. Freed pooled pages stay resident. |

The test-only core_engine constructor connects the fixture to the Rust engine.
A failed request ends its drive. No borrowed pointer survives a K call. On
a trap discard unpublished output and treat the charge as unknown.

## Reproduction

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE pointing at Exact3. Run `./check.sh` or `./check.sh bench`.
Use serial test execution for the process counter. The benchmark compares
upper median on the same seeded u64 samples. Record raw paired times and
storage before drawing conclusions.
