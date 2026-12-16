# Store holds, guards and fallback refusals

The [ledger](coverage.csv) covers this group's nine Rust files. K owns the
hold stack and its term storage, conflict policy, mask probes, row loan
transitions, conditional u64 edits, release order and fallback messages. The three source rows
are partial. The [Rust overlay](oracle/adapter.py) retains the concrete
row type, component operations, static source locations and
unwinding. It installs only the three adapted modules in scratch. The
lead's [combined runner](../check.sh) also installs other groups.

## Run

Use the pinned environment with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN and K_PIN or LASER_PIN. In a lane,
source lane-env.sh and RUST_TREE defaults to the lane's Rust directory.
The check writes build products beside CARGO_TARGET_DIR in scratch.
The lead supplies the frozen [types](../types.lsrk), shared
[loan provider](../shared/loan.lsrk) and unchanged vendor files. The
check verifies base content against the newest published snapshot.
All five shared game/data copies match commit 51cdc1130d. See
[the handoff](NOTES.md) for the older pin in the shared notes.

| Command | Evidence |
| --- | --- |
| `./check.sh` | [Differential, Lean, native owner, Wasm and Rust integration](evidence.json), delivery and [case traces](oracle/adapter/traces.json) |
| `./check.sh lending` | [Eight outcomes](oracle/review/lending.json) from the unchanged Rust owner and K for zero and one terms under both fault settings |
| `./check.sh delivery` | [Last-receipt publication, overflow and two obsolete sentences](oracle/delivery/evidence.json) |
| `./check.sh traces` | Repeat assigned tests individually using executables from the main check |
| `./check.sh audit` | Use kmutate --fast with seed 1 and at most 40 faults per edited file. The [report](audit.json) binds nine files to their inputs. See [equivalences](mutation-survivors.tsv) |
| `./check.sh join` | [All store declarations and committed K replay families](oracle/join.json) without Rust builds |
| `./check.sh bench` | [Optimized matched public operations](bench.json) with raw nanoseconds, checksum and peak RSS |

The [audit response](AUDIT-RESPONSE.md) covers the original 17 entries
and the owner lending and release boundaries. The 18th entry exercises
[held scalar rows](oracle/conditional/held.rs) in private test builds of
both stores. It compares one million setter results and row values. The
stock Cargo suites have no direct call to this setter. The new sweep
covers conditional.lsrk. The other eight retain their earlier hashes
and verify the generated K replay against its pre-merge digest.
The default check refuses all missing entries before the main Cargo
comparison. The K-only join and saved sweep validation need no Rust tree.

The lead invokes `./check.sh --joined REPORT` to attribute its own run.
The independent check compares stock and adapted Cargo results. It also
runs the ignored wide shape test and compares every outcome count. The
case list includes all expanded lending cells. One negative test only
exercises a Rust sentence checker. The delivery suite feeds both obsolete
texts into K alongside the current Rust answers.

## Interface and state

| Rust interface | K counterpart | State and effects |
| --- | --- | --- |
| At | GsHold.at, GsConflict.at | A stable slot identifies the host's static Location. GsAt and gs_at_text format file, line and column in K |
| ROWS, TERMS, FILTERS, COVERED | GS_NONE, GS_TERMS, GS_FILTERS, GS_NONE | No live row or private guard uses the sentinel index |
| Shape, ALL, of, push, terms | GsShape, gs_shape_push, gs_shape_next, gs_held | Empty span for ALL. K packs exclusion and fallback bits. K retains the ordered column IDs. Only typed roots persist in the host |
| Shape::matches, disjoint | gs_probe, gs_shape_matches, gs_shape_next, gs_shape_disjoint | K orders probes, reads one row from the current presence words and checks exclusions |
| Hold, lends | GsHold, gs_lends | GsHolds owns stack and term arenas. Slots stay stable through non-tail release |
| Conflict, via | GsConflict, gs_hold_conflict, gs_conflict_flags | K selects the slot, query, whole and mutable flags. The host resolves the optional source column |
| Holds::default, acquire, release, is_empty, writer | GsHolds, gs_acquire, gs_resume, gs_release, gs_empty, gs_writer over gs_holds_acquire, gs_scan, gs_holds_release, gs_holds_writer | K publishes or rolls back pending suffixes, retires released tops and finds the newest writer |
| Ref::new, Deref, Debug, Drop | GsRowLoan, gs_guard_new, gs_guard_read, gs_guard_drop | Reload the page for the host projection and Debug. Release the extra hold before the primary one |
| Mut::new, mark, Deref, DerefMut, Debug, Drop | GsRowLoan, gs_guard_new, gs_guard_read, gs_guard_write, gs_guard_drop, gs_guard_action, gs_guard_watch, gs_guard_offset | Publish readiness only after preparation. K checks the private offset on every access. Mark requests the uncounted touch. GsWatching.bits controls skip, open and close. The watch owner emits Wrote. A covered hold stays with the query |
| Mut::set_if_neq | gs_guard_set_u64, [gs_set_if_neq](../shared/groups/callbacks.lsrk), gs_guard_write | K compares and edits u64, skips equal values and selects detachment or reuse. Rust supplies custom C::ne for other types and publishes the edit after preparation |
| Door::{Row,Query,Whole,Own,Empty}, Row, SAY, CODES, through | gs_through, gs_say, gs_notice, gs_through_text, gs_through_bytes | K selects six codes, plans literal and borrowed spans and writes game/data arguments. The host lends names and paths, copies spans and raises the panic |

The drop program uses low nibble first. One releases the alternate,
two releases the primary, zero stops. Equal slot IDs in different
columns still require both releases.

## Scaffolding

Local oracle, owner test and benchmark Rust total 516 lines. The adapter
adds 170 Rust lines. The overlay generator uses 114 Python lines and the
control, integration and trace scripts use 408. Other local Python
drivers total 790 lines and K replay helpers total 363. Shared harness
sources used directly include 135 lines of hold and advice overlay
generators, 412 Rust lines for hold, advice, session and byte comparisons,
and 207 K replay lines in [the lead's oracle](../oracle). Generated ABI
code, shared drivers, vector data and harnesses earn no coverage.
