# exact-game-collide in Laser K

K computes ordered contacts, placement, nearest witnesses, separating axes, sweeps, rays, hit ordering, batch validity, derived-row decisions and heightfield audits. The caller supplies packed geometry and output slots. The contact buffer contains ordered entity keys followed by the phase. Shapes use tags 0, 1 and 2 for sphere, capsule and box. A placed row holds 17 u64 words. Triangle uses core tag 3. A sweep returns miss, exact, exhausted or refusal before the host publishes a Touch.

Rust still owns game registration, World and View storage, mark enumeration, result vectors, contact Data, source closures, debug cells and diagnostic delivery. A source supplies heights for each K request. K updates all six work counters and directs dirty-row ordering, list preparation, hit order and canonical contact encoding. The host retains const constructors and supplies Debug tokens for Unplaced. Rust stores the opaque audit handle. The generated bindings convert only fixed-width scalar, record and slice data.

## Shared records and host boundaries

For physics 3D, vendor [shared/collider.lsrk](shared/collider.lsrk) unchanged.
[EXPORTS.md](EXPORTS.md) fixes the two record layouts, page loans and
operation signatures. The [importing client](shared/check_collider.lsrk)
runs independently with `./shared/check.sh`. The same source joins the
collision library. The query adapter lends one admitted row to
`co_collider_read` and uses the returned layer and sensor words. Placement
takes its dimensions and offset from `co_collider_payload`. The registered
[World comparison](oracle/registered.rs) exercises multiword pages against
the original crate with 130 entities, three edits and two generations per
read. The engine retains registration, live World borrows and revisions.


K tracks owner generations, ignores stale marks and processes the dirty stream without a second copy. Stable hit sorting moves entire CoHitRow records, including the original float bits. CoTransition represents one contact per ABI element. The differential harness compares both the flat and typed sorts against 65,536 Rust events. A second [generator](oracle/hit_order.rs) checks 65,536 hits using Rust Hit::order. It verifies each field by bits and each original ordinal on stable ties.

K stores grid and audit records, requests keys for overlap lookup and formats nested shapes, poses and vectors from scalar tokens. The engine still supplies World and View objects, open callbacks, Data registration and typed panic delivery. The caller lends backing storage. All six affected files remain partial.

The separate [Wasm client](oracle/column.mjs) checks physical offsets
without using generated bindings. After `./check.sh build` run
`node oracle/column.mjs "$PORT_WORK/collide/port.wasm"` with an explicit
`PORT_WORK`. It populates a 512-slot page, tests both generations and
checks both mask rules for every ordered row pair.

## Reproduction

Use the pinned Laser and Lean tools in `LASER` and `LASER_LEAN_CHECK`. Set `K_PIN` to the compiler revision, `RUSTUP_TOOLCHAIN=1.100.1` and `RUST_TREE` to the pinned checkout. An unpacked Rust tree needs `EXACT3_PIN` or the `exact3-pin` file under `KPORT`. Use absolute scratch directories for `CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and optionally `PORT_WORK`. If omitted, the check uses the environment's `EXACT3_BASE` for the reference and creates a temporary output directory when needed. Python 3, Node, Clang, llvm-ar and the locked offline Cargo dependencies must be available. Select any required SDK in the environment.

Run `./check.sh` here. It verifies each vendor file against its manifest and the available base and game providers, queries Cargo for the actual reference libraries, compares regenerated vectors, verifies both targets with Lean and runs optimized native, sanitizer, Pilot and Wasm replays. Without `wasm-ld` it records the skipped Laser link and omits Wasm replay counts. It runs the fixed mutations, compares local counts with the original suite on this host and runs the dependent through the K overlay. A separate negative control bypasses an adapter entry. A compilation error cannot satisfy that control. A Rust test must fail.

The marker probe compares a public sweep through the axis of a vertical capsule. The vector replay also checks a sweep that reaches exactly half a unit and a one-ulp initial gap.

The small standalone `oracle/ties.rs` probe uses rustc without an Exact3 checkout. It measures which zero sign Rust selects for min and max in both operand orders. The four bits parameterize `CO_TIES` in the scratch join and the four affected result signs in the committed replay. The check independently harvests and compares the full Rust output, including those signs. A separate release test compares stable contact ordering against the Rust constructor over reversed pairs with repeated keys.

NaN results compare by class. Every other floating result compares by bits, including signed zero. Packed input words, hashes and diagnostic payloads retain their exact bytes. `env -u RUST_TREE ./check.sh build` needs no Exact3 sources. `./check.sh bench` records 11 paired samples with joint peak RSS. `./check.sh harvest` writes candidate Rust vectors. The scripts print the output directory, normally `${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/collide/`. Copy reviewed evidence, vectors or timings explicitly. The scripts never refresh tracked files in place.

The oracle and check driver contain 2207 physical lines including the standalone client and the adapter contains 790. These counts exclude generated vectors, bindings, measurements, mutation data and vendor files. No scaffolding counts as ported code. See [coverage](coverage.csv), [evidence](evidence.json), [audit response](AUDIT-RESPONSE.md) and [research](research.md).

## Adapter verification

Before compilation, `oracle/adapter/witness.py` checks the installed source hashes and ordered K call sites against [the reviewed manifest](oracle/adapter/entries.json). Any intentional change to an installed body requires review of its exact text, ordered calls and SHA-256. The check also tries restoring original files and deleting each call in memory. Only the integration library records entry flags, using atomic stores and writing a trace on process exit. Every direct K target in the manifest must run in the positive integration stage. The separate bypass test contributes no hits. Evidence lists the targets as `integration.bindings.entered`. A hit establishes entry, without proving every caller or branch executed.

The [substitution check](oracle/adapter/substitutions.py) builds candidates from the stock Rust files. Each discards one generated call and retains every name in order. The source gate must refuse each candidate before compilation. The [record](oracle/substitutions.json) counts rejected source variants separately from compiled tests. The ordinary check writes substitutions.json alongside evidence.json.

## Mutation replay

With the tool environment exported, a scratch TMPDIR and Wasm tools installed, run the following from this package.

    kmutate FILE.lsrk --root "$PWD" --max 40 --jobs 2 --fast './check.sh wasm-replay' --run './check.sh replay'

For the shared file, run the same command inside `shared/` with
`FILE.lsrk` set to `collider.lsrk`. That sweep uses just the direct
import client and has its own [input manifest](shared/sweeps.json).
The ordinary check also verifies the [40 outcomes](shared/kmutate.tsv).

For the remaining files, the fast path joins the copied files and compares the committed Rust vectors and private tests under Wasm. Only surviving edits need the full replay. The ordinary check verifies [current sample inputs](oracle/sweeps.json), the [results](oracle/kmutate.tsv) and the [equivalence explanations](mutation-survivors.tsv). Older samples retain their original pins as history. The separate fixed list runs on every full check. With Wasm available, the first failure is identified by its one-based case number or K trap status. A successful Wasm run falls through to the native, sanitizer and Pilot tests. Builder failures never qualify as fixed-mutation detections.

The receipt and panic payload helpers have direct replay evidence at rung 2.

The [per-file pins](oracle/kmutate-pins.tsv) identify the compiler and source for each sampled file. The public record declarations in rows.lsrk have no mutation sites. The check stages that import next to both programs and records its digest. The Laser v2 report must contain exactly the requested suite with a complete status and no entry errors.

## Interface

The last column describes the owner. An entry marked host remains in the original package. Re-exports share the defining row. The planned name is retained for each missing operation. Input loans end on return. A trap discards unpublished output and leaves the charge unknown.

| Rust item | K implementation or outstanding target | State and publication |
|---|---|---|
| contact · `Phase` | `co_transitions phase word` | Contact list owns stable pair order and validity |
| contact · `Contact` | `co_transitions row` | Contact list owns stable pair order and validity |
| contact · `Contact::new` | `co_pair_order` | Contact list owns stable pair order and validity |
| contact · `Contacts` | `co_transitions` | Contact list owns stable pair order and validity |
| contact · `Contacts::new` | `co_transitions` | Contact list owns stable pair order and validity |
| contact · `Contacts::new_seeded` | `co_transitions with by_phase` | Contact list owns stable pair order and validity |
| contact · `Contacts::len` | Host, planned `co_transitions_len` | Rust retains this interface and its storage |
| contact · `Contacts::is_empty` | Host, planned `co_transitions_is_empty` | Rust retains this interface and its storage |
| contact · `Contacts::iter` | Host, planned `co_transitions_iter` | Rust retains this interface and its storage |
| lib · `Collider` | `CoCollider`, `co_collider_find/store/remove/read` | K owns the page operations. World lends the columns |
| lib · `Collider::new` | `co_collider_new` | K returns the row by value. Rust retains its const API |
| lib · `Collider::sensor` | `co_collider_sensor` | K returns the row by value. Rust retains its const API |
| lib · `Collider::at` | `co_collider_at` | K returns the row by value. Rust retains its const API |
| lib · `Collider::on` | `co_collider_on` | K returns the row by value. Rust retains its const API |
| lib · `Collider::touches` | `co_collider_touches` | K returns the row by value. Rust retains its const API |
| lib · `Derived` | `co_update marker bit` | Capability owns marks, derived rows and work counts |
| lib · `register` | Host, planned `co_register` | Rust retains this interface and its storage |
| lib · `Collide` | Host, planned `co_collide` | Rust retains this interface and its storage |
| lib · `Work` | `co_work` | K checks and increments six fields. Rust stores the typed cell |
| lib · `Seed` | `u32 mask in declaration order` | Capability owns marks, derived rows and work counts |
| lib · `work` | Host read of the work cell | Rust retains this interface and its storage |
| lib · `reset_work` | Host, planned `co_reset_work` | Rust retains this interface and its storage |
| lib · `search_steps` | Host, planned `co_search_steps` | Rust retains this interface and its storage |
| lib · `remove` | Host, planned `co_remove` | Rust retains this interface and its storage |
| lib · `among` | Host, planned `co_among` | Rust retains this interface and its storage |
| lib · `alive` | Host, planned `co_alive` | Rust retains this interface and its storage |
| lib · `of` | Host, planned `co_of` | Rust retains this interface and its storage |
| lib · `record` | Host, planned `co_record` | Rust retains this interface and its storage |
| lib · `ask_again` | Host, planned `co_ask_again` | Rust retains this interface and its storage |
| lib · `refresh` | `co_refresh + co_columns + co_marked + co_dirty + co_update + co_publish` | Capability owns marks, derived rows and work counts |
| lib · `inject` | `co_seed` | Host writes the capability mask |
| near · `Core::shifted` | `co_shift` | Pair call owns witnesses and axis scratch |
| near · `Core::reach` | `co_reach` | Pair call owns witnesses and axis scratch |
| near · `Core::bounds` | `co_bounds` | Pair call owns witnesses and axis scratch |
| pair · `Touch` | `co_touch` | Pair call owns iteration and exhaustion |
| pair · `STEPS` | `co_pair steps = 64` | Pair call owns iteration and exhaustion |
| pair · `overlaps` | `co_pair op 0` | Pair call owns iteration and exhaustion |
| pair · `Found::touch` | `co_touch` | Pair call owns iteration and exhaustion |
| pair · `sweep` | `co_pair op 1` | Pair call owns iteration and exhaustion |
| pair · `sweep_traced` | `co_pair op 1 with steps` | Pair call owns iteration and exhaustion |
| pair · `ray` | `co_pair op 2` | Pair call owns iteration and exhaustion |
| pair · `ray_direction` | `co_ray_direction` | Pair call owns iteration and exhaustion |
| placed · `Shape` | `CoShape`, `co_sphere`, `co_capsule`, `co_box` | K stores the variant and exact dimension words |
| placed · `Unplaced` | `co_place status 1 through 4 + co_debug_value + co_unplaced` | Checked placement owns core and radius |
| placed · `Placed` | `CoPlaced` | Checked placement owns core and radius |
| placed · `Placed::new` | `co_place` | Checked placement owns core and radius |
| placed · `Placed::bounds` | `co_limits` | Checked placement owns core and radius |
| placed · `place_seeded` | `co_place with seeds` | Checked placement owns core and radius |
| source · `Part` | `u64` | Source owns grid and revision, query borrows samples |
| source · `Part::cell` | `co_part_cell` | Source owns grid and revision, query borrows samples |
| source · `Part::index` | `co_part_index` | Source owns grid and revision, query borrows samples |
| source · `Part::as_cell` | `co_part_as_cell` | Source owns grid and revision, query borrows samples |
| source · `Part::as_index` | `co_part_as_index` | Source owns grid and revision, query borrows samples |
| source · `Source` | Host, planned `co_source` | Rust retains this interface and its storage |
| source · `Source::owner` | Host, planned `co_source_owner` | Rust retains this interface and its storage |
| source · `Source::on` | Host, planned `co_source_on` | Rust retains this interface and its storage |
| source · `Source::sweep` | `co_range + co_pair + co_source_hit for heightfields` | Source owns grid and revision, query borrows samples |
| source · `Source::overlaps` | `co_pair for heightfields` | Source owns grid and revision, query borrows samples |
| source · `Changes` | Host, planned `co_changes` | Rust retains this interface and its storage |
| source · `Changes::changes` | `co_version + co_compare_grid + co_window + co_digest + co_observe` | Source owns grid and revision, query borrows samples |
| source · `Heightfield` | `co_cell_request + co_height_request + co_triangles + co_window` | Source owns grid and revision, query borrows samples |
| source · `Heightfield::new` | Host, planned `co_heightfield_new` | Rust retains this interface and its storage |
| source · `Heightfield::versioned` | Host, planned `co_heightfield_versioned` | Rust retains this interface and its storage |
| source · `Heightfield::seeded` | Host, planned `co_heightfield_seeded` | Rust retains this interface and its storage |
| source · `Part::bits` | `co_part_bits` | Source owns grid and revision, query borrows samples |
| wide · `W` | `CoW` | Caller owns wide values and stack buffers |
| wide · `W::ZERO` | `co_zero` | Caller owns wide values and stack buffers |
| wide · `W::X` | `co_basis(0)` | Caller owns wide values and stack buffers |
| wide · `W::Y` | `co_basis(1)` | Caller owns wide values and stack buffers |
| wide · `W::Z` | `co_basis(2)` | Caller owns wide values and stack buffers |
| wide · `W::new` | `CoW` | Caller owns wide values and stack buffers |
| wide · `W::of` | `co_xyz` | Caller owns wide values and stack buffers |
| wide · `W::narrow` | `co_wide op 14` | Caller owns wide values and stack buffers |
| wide · `W::at` | `co_at` | Caller owns wide values and stack buffers |
| wide · `W::dot` | `co_dot` | Caller owns wide values and stack buffers |
| wide · `W::cross` | `co_cross` | Caller owns wide values and stack buffers |
| wide · `W::length` | `co_len` | Caller owns wide values and stack buffers |
| wide · `W::most` | `co_most` | Caller owns wide values and stack buffers |
| wide · `W::abs` | `co_abs3` | Caller owns wide values and stack buffers |
| wide · `W::max` | `co_high` | Caller owns wide values and stack buffers |
| wide · `W::min` | `co_low` | Caller owns wide values and stack buffers |
| wide · `W::unit` | `co_unit` | Caller owns wide values and stack buffers |
| wide · `W::across` | `co_across` | Caller owns wide values and stack buffers |
| wide · `Few` | `co_segment_box + co_edge + co_depth` | Local cut array and streamed edges or axes |
| wide · `Few::new` | `co_segment_box + co_edge + co_depth` | Local cut array and streamed edges or axes |
| wide · `Few::push` | `co_segment_box + co_edge + co_depth` | Local cut array and streamed edges or axes |
| wide · `Few::as_slice` | `co_segment_box + co_edge + co_depth` | Local cut array and streamed edges or axes |
| wide · `Few::as_mut_slice` | `co_segment_box + co_edge + co_depth` | Local cut array and streamed edges or axes |
| wide · `below` | `co_outward down` | Caller owns wide values and stack buffers |
| wide · `above` | `co_outward up` | Caller owns wide values and stack buffers |
| wide · `outward` | `co_outward` | Caller owns wide values and stack buffers |
| world · `Filter` | `co_allows inputs` | Caller lends rows. Rust owns View, buffers and results |
| world · `Filter::ALL` | Host, planned `co_filter_all` | Rust retains this interface and its storage |
| world · `Filter::EVERY` | Host, planned `co_filter_every` | Rust retains this interface and its storage |
| world · `Filter::layers` | Host, planned `co_filter_layers` | Rust retains this interface and its storage |
| world · `Filter::except` | Host, planned `co_filter_except` | Rust retains this interface and its storage |
| world · `Filter::sensors` | Host, planned `co_filter_sensors` | Rust retains this interface and its storage |
| world · `Filter::allows` | `co_allows` | Caller lends rows. Rust owns View, buffers and results |
| world · `Ray` | `co_ray_check inputs` | Caller lends rows. Rust owns View, buffers and results |
| world · `Probe` | `co_place inputs` | Caller lends rows. Rust owns View, buffers and results |
| world · `Cast` | `co_swept_bounds inputs` | Caller lends rows. Rust owns View, buffers and results |
| world · `Hit` | `co_touch + co_order` | Caller lends rows. Rust owns View, buffers and results |
| world · `Hit::new` | Host, planned `co_hit_new` | Rust retains this interface and its storage |
| world · `Hit::of` | Host, planned `co_hit_of` | Rust retains this interface and its storage |
| world · `Hit::order` | `co_order` | Caller lends rows. Rust owns View, buffers and results |
| world · `Overlap` | Host, planned `co_overlap` | Rust retains this interface and its storage |
| world · `Overlap::new` | Host, planned `co_overlap_new` | Rust retains this interface and its storage |
| world · `Colliders` | Host, planned `co_colliders` | Rust retains this interface and its storage |
| world · `Colliders::candidates` | Host, planned `co_colliders_candidates` | Rust retains this interface and its storage |
| world · `Colliders::reader` | Host, planned `co_colliders_reader` | Rust retains this interface and its storage |
| world · `Colliders::placed` | `co_place` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::raycast` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::raycast_each` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::raycast_all` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::raycast_all_each` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::overlap` | `co_allows + co_pair` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::overlap_each` | `co_allows + co_pair` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::overlapping` | `co_allows + co_pair` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::overlapping_each` | `co_allows + co_pair` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::sweep` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::sweep_each` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::sweep_all` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| world · `Colliders::sweep_all_each` | `co_allows + co_pair + co_order + co_sort_hits for lists` | Caller lends rows. Rust owns View, buffers and results |
| contact · Contacts Data, SavedField, IntoIterator | `co_contact_header + co_contact_bytes` and host Reader, shape and iter | Rust owns schema, iterators and registration |
| lib · list, Collide Capability | Host, planned `co_list, co_capability` | Rust owns schema, iterators and registration |

## Delivery wire format

`co_receipt` writes tagged arguments into a caller-owned byte slice. The input is a preorder sequence with a root marker, five-byte codes, nested markers, eight-byte numeric slots and length-prefixed text. Text passes through the vendored data UTF-8 check. A return of u32::MAX discards the unpublished bytes. This writer has direct differential evidence. The overlay retains Rust panic payloads and caller tracking.

K selects `co_debug_mask` and assembles 18 templates with `co_message`. Rust formats individual tokens and delivers the typed panic.
