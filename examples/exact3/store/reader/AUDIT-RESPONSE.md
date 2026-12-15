# Response to the audits of store/reader

Two reports reached this lane on 2026-12-15: round 1 (Fable 5.2, at
`95645d51d`) and round 2 (neon, at `aa1a78cb3`). Round 2 judged a revision of
the integration branch that held none of this lane's fixes, so its findings
1 to 3 and 6 to 8 restate round 1. The table says where each finding was
fixed: **A** in commits `527a115f7` and `3610b8de3` on this branch, before the
round-2 report arrived (it was not sent to the lane when it was written);
**B** in the commits after it. Every finding was checked again against the
tree as it is now. Counts are from the run recorded in `evidence.json`.

| Finding | Fixed | The check that holds it |
|---|---|---|
| 1 synced and moving reads cut logs at a set-aside head | A | `generated.sh` (Rust and K on generated images), `regression.py`, `mutants.py` |
| 2 memory quadratic in a claimed log | A | `generated.sh` (`generated_claimed_log`), budget sweeps in `regression.py` |
| 3 `native_log_end` refused offsets Rust accepts | A | log-end vectors in `regression.py`, `mutants.py` |
| 4 no dependent reaches the native reader | A (generator), B (file-host) | `generated.sh`, `adapter/host.sh` |
| 6 check did not run from a clean clone | A | the whole `check.sh` |
| 7 stale evidence | A, B (rerun under 91ed8193) | `evidence.json` |
| 8 accepted mutations | A, B | `mutants.py oracle/audit-mutations.tsv`, kmutate (below) |
| 10 part header checked before its footer and commit bound | B | `generated.sh` (part edits 30 to 34), `regression.py` |
| 11 adapter tests pass when Rust answers | B | `adapter/r9.sh` |
| 12 stale vendored base | A (moved to 006), B (base_case stage) | `refresh.py vendor/base/006`, `base_case.sh` |

## 6. check.sh did not run from a clean clone (release/deps)

cargo 1.100.1 writes no `release/deps`. `oracle/linkargs.py` reads cargo's
`--message-format=json` output and writes the `-L` and `--extern` arguments
for the rlibs cargo reported (WORKAROUNDS R1); every bare `rustc` link
(`selector.sh`, `native.rs`, `replay.rs`, `base_case.sh`) uses that file or
links only the K archive. Bare `rustc` builds turn off the reference
profile's thin LTO. No script names a lane or an absolute path; tools and
trees come from `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE` (or `EXACT3_BASE`),
`CARGO_TARGET_DIR` and `LASER_CACHE_DIR`.

## 1. A head above every valid root cut the logs (wrong answer)

`sr_decode` (`native.lsrk`) keeps a cut flag: when the chosen head's root is
in no slot, the logs are not cut at that head's ends, as Rust's `under_head`
holds no root and truncates nothing. When one file holds both the frozen
and the live segment, the cut is the lower of the two limits, as in Rust.

The round-1 input and four variants (including the round-2 one: durable
head end 8192, set-aside head end 4096) are `g_audit_images` in
`oracle/generated/native_images.rs`. The generator that found the class is in the check
(`generated_native_images`): root and head fields rewritten under resealed
checksums, durable heads above every root, logs of one to three segments,
parts, multilevel tables, value files and overflow lists, read through
`read_native`, `read_native_synced`, `read_native_moving`, `native_head` and
`native_log_end` by Rust and K in one process. Before the fix it reported 14
differences of this class and a panic; now RUN_IMAGES images match. The kept
cases are committed in `oracle/vectors.bin.gz` and replayed with no Rust
tree by `oracle/regression.py`; the K before the fix fails that replay.

## 2. Memory grew with the square of a claimed log

`sr_record` (`log.lsrk`) releases the copy of every probe no row refers to
(`sr_drop`), and `sr_probe` refuses a record whose span with the unit
padding overruns the file before copying it (`sr_span`). The 1,100-unit
claimed log is `generated_claimed_log`: both answer `Store`, K in RUN_CLAIMED
(the test fails above 60 s). `oracle/budget.lsrk` reads three small stores
with every arena budget from their size up and requires each answer to be
status 21 or Rust's answer, which holds every capacity branch on the path
(two of them were kmutate survivors).

## 3. native_log_end refused offsets Rust accepts

`sr_native_log_end` (`walk.lsrk`) takes `from` as u64; an offset at or past
the log's end answers `(from, true)` as Rust does. The adapter passes `from`
and the moving read's `attempts` as u64. `oracle/boundary.lsrk` no longer
pins the refusal. The log-end vectors hold 4,294,836,224, 4,294,963,200,
4,294,967,295, 2^32 and 2^40 with Rust's answers (`oracle/chain.rs`, tag 5).

The one limit left is the arena: a store of 2^31 bytes or more answers 21
where Rust reads it (BLOCKERS.md, `repro/arena_limit.lsrk`). The coverage
rows of `lib.rs` and `native.rs` name it, and are `partial` for it (R12).

## 4. No dependent reached the native reader

`oracle/adapter/host.sh` runs the library tests of `exact-store-file-host`,
the native production writer, unmodified, with every public reader body
routed to K. Those tests write native stores through the real writer and
read them back through `read_native`, `read_native_synced`,
`read_native_moving`, `native_head` and `native_directory`: RUN_HOST.
The generator above supplies the images the writer does not make (damaged
slots, parts, tables, value files and lists).

## 10. A part's header was checked before its footer and commit bound

Rust's `parted` reads each part's footer (`footer`, RunFooter) and its last
commit against the root's (`Sequence`) before `run` checks the part's
header. `sr_take_part` (`parts.lsrk`) now calls `sr_footer` (`run.lsrk`, the
footer test `sr_run` also uses) and the commit bound before `sr_run`.
`g_parts_store` gained five edits: a damaged part header together with a
footer of depth 0 or a last commit of 999, each of those alone, and the
damaged header alone. Rust and K agree on all of them; the kept cases are
committed, and the K before the fix fails their replay (RUN_F10).

## 11. The adapter tests passed with Rust answering (R9)

`oracle/adapter/r9.sh` builds the library once for each routed function
with that K export answering wrongly at entry (`oracle/adapter/r9.tsv`:
`read`, `read_numbered_directory`, `read_native`, `read_native_synced`,
`read_native_moving`, `native_log_end`, `native_directory`, `native_head`)
and runs the integrated tests over it: the reader's and the web crate's
(`run.sh`), then the file host's (`host.sh`) where those pass. Every run must
fail; a route that let Rust answer would pass, and the stage would fail.
RUN_R9.

## 12. Stale vendored base

The crate vendors `vendor/base/006/text.lsrk`, byte for byte the newest
snapshot; `check.sh` runs `../../base/refresh.py vendor/base/006` first,
which prints the snapshot each file equals and fails on an edited or older
copy (R13). The library exports `base_case` from that file, so
`oracle/base_case.sh` compares it with this rustc's `to_uppercase` and
`to_lowercase` on all 1,112,064 scalars: no difference (the 41 the auditor
found were in snapshot 002).

## 8. Mutations the check accepted

All sixteen faults of both reports are rows of `oracle/audit-mutations.tsv`,
with the kmutate survivors that a vector or test now holds;
`oracle/mutants.py` seeds each into a copy and requires
`oracle/regression.py` to fail. RUN_MUTANTS.

kmutate ran on every implementation file with
`--run 'python3 oracle/regression.py'` (40 faults a file, the default).
RUN_KMUTATE

Each survivor got a vector or test, or a line in `mutation-survivors.tsv`
saying why the changed program is the same program:

RUN_SURVIVORS

## 7. Evidence

`oracle/evidence.py` writes `evidence.json` in the crate directory: the
compiler commit from `K_PIN` and the compiler checkout, `rustc --version`
and `cargo --version` as they ran, the Exact3 pin, the host, and each
stage's command, exit status and counts. The committed file is the one the
run under compiler 91ed8193 wrote.

## What is still open

RUN_OPEN
