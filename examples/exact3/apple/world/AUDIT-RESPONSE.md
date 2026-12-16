# Response to the Apple world audit

For the subsequent Update 7 run see [the current report](REPORT.md).
The counts below describe the earlier audit response.

The review of `49a000de2` confirmed four complete and three partial
source files at rung 2. It found no wrong K answer in its 103 extra
inputs and no surviving K mutation in its 14 cases. It did find two
reproduction problems and an adapter fault that the old checks missed.
The following results use Laser `9d7587d8` and Exact3 `fa6a2bcc0b30`.

## F1 — clean checkout

I reproduced the assertion on `vendor/game/core/content/authoring.lsrk`.
The old check compared every archived dependency with its live sibling,
including files absent from the join. I refreshed the eleven changed
files and added three from the integrated dependency tree. The check
now validates the complete 300-file inventory and its SHA-256 digests
against [the committed manifest](vendor.sha256). All six base files
must separately match the newest snapshot, currently 006. A scratch
copy passed these checks. Appending a newline to the archived authoring
file made the same check fail with that file's name.

I ran `./check.sh` from a clean local clone of `a83d569af`, with just
Apple world and base selected under Exact3, the lane variables unset,
a fresh Laser cache and separate output directories. Cargo reused
its offline cache. Neither the game nor the GPU sibling was present.
The check reached the final summary. The full suite outcome and the
remaining Metal failure are recorded below.

## F2 — leave tracked evidence alone

The runner writes harvested Rust answers, current evidence and all
repeat and conditional results under `$CARGO_TARGET_DIR/aw/reports`.
The harvest must match both committed text files. The runner removes
prior suite summaries and logs before starting. An intentionally
interrupted earlier build stopped with “Core check incomplete. No
repeatable suite was produced.” It never tried to repeat a missing
binary. The core, repeats and conditional build each report their own
failures. After the complete command, `git status --porcelain --untracked-files=all`
was empty in the clone. The six outputs were present under the target.
I compared both text files and copied the reviewed JSON snapshots
separately into the lane branch.

## F3 — a call can discard its answer

[The new integration control](oracle/influence.py) links two actual K
archives into separate builds of the same seven Rust adapter probes.
Each probe must observe both the ordinary result and a precise change
produced in K. The probes cover event nanoseconds, byte equality,
record wake, anchor depth, HID lookup, origin bytes and the view clamp.
All seven passed with each archive. The runner then restores a clean
overlay for the unmodified Rust suites.

I repeated the reviewer's fault in a disposable store driver. It called
`aw_compare` and `aw_equal`, then returned Rust's `a == b`. The trace
recorded both names. Against the changed archive, `store::aw_result_store`
failed with actual true and expected false. The other six probes passed.
The integration gate requires all seven in each arm. This checks one
result path per source file. Binding reachability and named thread
observations alone cannot establish that every answer is used.

## Wasm stack and platform differences

I removed the ineffective linker option. All 61 Wasm tests passed with
the default stack. Module size is recorded per build. The review was on
Linux x86_64 and reported no GPU adapter for one Chronobounce case.
This rerun was on macOS arm64. It does not establish Linux GPU behavior.

## K changes on the partial rows

- `lib.rs` publishes readiness before loading gamepad demand in the Rust
  reference. The new order test failed on all three arms before the fix
  (58/59). K now issues two separate requests in that order, then uses
  the observed value to choose wake and run actions.
- `ffi.rs` now takes the name loan before the optional directory loan
  under K control. The mount tests check null or invalid text, both
  refusal paths, an absent directory and successful dispatch.
- `hosted.rs` now passes EXAW metadata in 9-, 4- and 17-byte windows.
  K checks the u64 total and writes the two low 32-bit wire lengths.
  The wide test uses metadata for two maximum-length sections and
  checks short windows and totals one byte either side. It does not
  allocate an eight-gigabyte game. The guest owns both byte payloads.

The [coverage table](coverage.csv) retains all 15 rows. The outstanding
interfaces and unrelated test cases are detailed in [BLOCKERS.md](BLOCKERS.md).

## Differential and integration results

The [generated evidence](evidence.json) covers the clean run. The fixed
comparison matched 584 Rust answers. All 61 K tests passed on the three
arms and Wasm, including a separate run with the Rust tree variables
unset. The generated stage compared a million iterations across 20
entries and all 1,112,064 Unicode scalars. The separate million-input
libm comparison found zero differences. All 123 binding controls
detected the successful early return.

The [audit fault replay](oracle/audit-mutations.json) passed 61/61
on unchanged K and rejected all 14 independent faults. The larger
survey used `kmutate FILE.lsrk --root . --max 40 --jobs 2 --seed 17`
with `python3 -B oracle/fault.py FILE.lsrk` as the run command for
each of the 12 implementations. All 69 distinct test subsets passed
on unchanged code. Of 473 faults, 458 were refused and 15 are
[explained equivalents](mutation-survivors.tsv). None timed out.
At the new three-byte cut boundary, subtracting three from three
produces the same zero offset as the early return.

Chronobounce passed 7/7. The stock and integrated Apple suites both
passed 73/74. Each failed the unchanged Metal resume assertion at
`d33_and_m3_m4.rs:259` with three pictures before and after resume,
no termination and no refusal. Stock then passed two of three isolated
tries and the integrated build passed none. This difference remains
unresolved. All 60 anchor repeats and all 66 tests in the two-contact
and offscreen snapshot configuration passed. The final summary
returned exit status 1 for M4, which precludes rung 3. The 69 named
default Apple test threads that reached K establish execution only.
See [the report](REPORT.md) for details.
