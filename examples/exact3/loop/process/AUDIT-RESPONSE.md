# Response to the second process group audit

The second audit (fable, revision 03cc7428, compiler 335a4d45) gave
VERIFIED WITH GAPS: three accepted mutations (F2, F3, F4) and serde_json
message differences on malformed holders (F1). The work below is on
compiler 3214567e (Update 7), merged with `origin/port/exact3` at
aa4e82d684. Each row names the check that now refuses the finding.

| Finding | Change | Check that covers it |
|---|---|---|
| F1 holder texts | K now matches serde_json on every class the audit listed: an unfinished or trailing-comma sequence, a long third element, duplicate keys followed by white space, truncated numbers, trailing commas in ignored values, bad second surrogates. A further class found by my own fuzzing, two numbers fused when masked (`[1-400]`), is fixed in `lease.lsrk` (`after`). | 40 Rust-captured holder vectors (rows 436 to 475 of `oracle/vectors.json`), red before each fix: rows 436 and 454 on the audited K, row 458 on the K before the fused-number fix. The generate stage now compares 2,029,288 holders with serde_json, 1,029,288 of them made by truncating, replacing, inserting and deleting bytes of a corpus; 0 differences in verdict, value or text. |
| F2 pid bound on lease start (a2) | Test on both sides of the bound. | `test_lo_process_lease_pid_limit` (pids 4294967294, 4294967295 accepted, 4294967296 refused); a2 is a named fault in `check.py`, refused under `rung2.audit`. Rust cannot send the third: `Holder.pid` and `std::process::id()` are `u32`. |
| F3 `+` after the first byte (a9) | Vectors `1+`, `++1`, `1+2`, `+12`, `1++`, `+`, `+0`, `0+1` from Rust; the pid grammar of `oracle/process_cases.rs` gains `n+`, `++n` and `a+b`. | Rows 476 to 483; a9 named fault refused; 1,000,000 generated pids. |
| F4 lossy flag bound (a7) | Flags 0 to 3 on both run operations. | `test_lo_process_lossy_flag_limit`; a7 named fault refused. |
| Note: usage overflow traps | K wraps as release Rust does and reports which operation overflowed; the adapter lets rustc apply its own `overflow-checks` setting to that operation. | `check.sh overflow` builds a probe four ways (`overflow-checks` and `debug-assertions` varied independently): 10 cases, 7 panics with checks on, 0 off, K equal to Rust in each. `test_lo_process_usage_wrap`, `test_lo_process_usage_overflow`. |
| a3 (not a finding) | Fixed vectors for `/d/.a`, `/d/.a/`, `/d/..`. | Rows 484 to 486; a3 named fault refused by the replay itself now, not only by the generator. |

## Further gaps found and closed in the same pass

- **R12, a limit below the binding's own.** Command output was held in one
  u32 loan, so a log of 4 GiB was refused where Rust answers. K now reads
  the log in windows (state words 34 and 35, see NOTES.md): it validates
  each finished prefix, keeps at most three bytes of an unfinished scalar
  and reports a u64 total. The adapter converts lossy output in 8 KiB
  loans cut by the new `lo_process_log_prefix`. Covered by
  `test_lo_process_log_windows`, `test_lo_process_log_window_run` (a whole
  20,000-byte run through `lo_process_step`, euro signs across both cuts,
  invalid bytes in the first and last window, lossy and strict), a
  generated `split_log` projection of 1,000,000 cases against
  `String::from_utf8_lossy`, and a bypass witness that captures 8,195 bytes
  through the real adapter.
- **Mutation sweep, Update 7.** `kmutate` on run, lease, host, reap and
  step, 40 faults each: 182 refused at once, 18 survivors. 16 now fail a
  new vector or test on all three arms; 2 are equivalent with a line in
  `mutation-survivors.tsv`. See `oracle/update7/README.md`. The lease
  survivors were refused by linking each mutant to a serde_json harness
  and turning its first differing documents into Rust-captured vectors.
- **Cached sweeps name their inputs.** `oracle/update7/manifest.json` and
  `recheck.json` hold the hashes of every input and the compiler pin;
  `check.sh` records under `sweeps` whether each still holds.
- **Lease survivor lines.** Three older `mutation-survivors.tsv` lines for
  `lease.lsrk` named line numbers from older text; they now name the
  current lines.

## Clean checkout

`check.sh` names no lane path and no absolute path; tools and trees come
from `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE` (or `EXACT3_BASE`),
`CARGO_TARGET_DIR` and `LASER_CACHE_DIR`. `build` and `fault` need no Rust
tree. The final run was made from a fresh clone of this branch with only
`~/k-port/env.sh` sourced plus `RUST_TREE`, the cache directories and
`CARGO_BUILD_JOBS`. Its results are in `evidence.json`; see research.md,
"Second audit and Update 7".

## What stays open

- Both production rows stay `partial` at rung 2. Rust keeps the OS calls,
  handles, clocks, `Command`, `wait4`, signal tokens and unwind guards.
- A holder file of 4 GiB or more and a configuration region over
  1,073,741,823 bytes are refused by u32 slices.
- serde_json texts outside the generated grammar and edits are unproven.
- Rung 3: the crate has no dependent, and the stock Darwin `ps` test fails
  the same way with and without K.

# Response to the first process group audit

The audit assessed revision 0b618a2e6 with K 9d7587d8. I merged
513a16a27 and used the then-current compiler and checker, 91ed8193.
For the later 335a4d45 run see research.md and oracle/update6/.
The audit did not identify a wrong K answer or an overstated Rust
replacement. It found two missing lease checks. I reproduced both
survivors with the earlier 49-test replay on all three arms before
changing the tests.

### F1 and m4 — dot-file holder path

The capture in oracle/capture.rs now acquires real Unix leases in a
temporary directory. It reads the holder selected by Rust, normalizes
the temporary prefix and PID and checks removal on drop. The six
published-file vectors include .lock, a.lock, .a.lock and b. The K
replay observes the holder throughout operation 4. It requires
`/d/.lock.holder.json` for `/d/.lock` and `/d/a.holder.json` for
`/d/a.lock`. The adapter witness opens a real .lock as well.

Exploring the audit's neighbouring names found an additional difference.
The pinned Rust `Path::with_extension` produces `/d/..` for `/d/..b`
and `/d/..holder.json` for `/d/..b/`. A real acquisition of ..b
failed to persist with OS error 22 on Darwin. K previously projected a
different name. The new path vectors first failed at rows 281 and 289
on all three arms. Correcting the parent span and trailing components
exposed failures at 283 and 290 for ..b and .. respectively. K now
retains the original spelling of interior components, handles the
one-dot stem and preserves paths with no final file name. The adapter
witness checks publication failure in a private subdirectory.

### F2 and m5 — saturated lease expiry

The original saturate vector exercised the arithmetic helper. The new
lease rows drive parent creation, open, lock, clock, temporary file,
write, flush, publish, check, unlink, unlock and close. With a nonzero
clock and u64::MAX seconds the expiry must remain u64::MAX, the exact
serialized JSON must match Rust, and the lease must still be live.
A separate test drives the clock reply with a fixed lifetime of 30
seconds just below, at and just beyond the addition limit. The original
ordinary-lifetime test still checks immediately before and at expiry.

### Other review points

* The fast replay now includes the auditor's m7 input `[4832530565,0]`,
  the maximum u32 PID and the next integer. The generated comparison
  still tests the original derived Holder only on the reference side.
* The normal check applies m1 through m9 separately and records failing
  tests under rung2.audit in evidence.json. A missing compiler or a
  failed sanitizer launch cannot satisfy the audit mutation check.
* The audit host stalled during sanitizer startup. The local check still
  requires native O3, ASan/UBSan and Pilot. No arm is skipped.
* All nine base files are checked byte for byte against the newest
  snapshot. No refresh was indicated in STALE-BASE.tsv.
* K now renders six fixed lease and process refusals. The driver still
  performs OS calls, retains handles and error objects and renders
  some path, toolchain and configuration diagnostics. The two production
  rows remain partial. See coverage.csv and NOTES.md.

### Reproduction

Use the compiler environment, set RUST_TREE to the pinned Exact3
checkout and run `bash check.sh` in this directory. The full run
records both Rust binaries' results, including failures, in evidence.json.
The check consumes the original Rust only for its oracles and overlays.
I verified `build` and `fault` from outside a fresh checkout with
RUST_TREE, EXACT3_BASE, LANE_ROOT, CARGO_TARGET_DIR and LASER_CACHE_DIR
unset. Both commands passed. The standalone replay used all three arms.
The joined probe passed all five walks. The 15 million native comparisons
include a million generated holder paths with 23,436 missing parents.

### Additional sampling

I ran `kmutate FILE.lsrk --root . --run 'bash check.sh fault' --seed 23 --max 8`
once per implementation file, plus oracle/fixture.lsrk. The command
joins the copied sources and compares the committed vectors. The logs
in oracle/audit/ cover 96 trials. The initial samples rejected 82.
The expanded 60-test replay rejected 13 of the 14 remaining edits.
The change on commands.lsrk line 74 is equivalent because an absolute
path always begins with a slash. See mutation-survivors.tsv.

The audit used `python3 -B oracle/recheck.py audit` with CARGO_TARGET_DIR
set to repeat the survivor checks on a fresh copy. For current sources
use [the Update 6 instructions](oracle/update6/README.md). Each changed test result is
listed in oracle/audit/recheck.json. The added cases cover exact and
short output loans, failed growth and digest replies, parent traversal,
typed map values, invalid text recovery, PID digits and overlong replies.
The sample does not exhaust the program.

### Clean checkout results

The clean runs at 9348a218f and ede97c054 passed 60 tests per arm
and compared 399 Rust vectors. The recorded replay and mutation
results were identical after the destructor fix. The three arms agreed on each failing value below. The two
fixed-refusal rows added after the initial red run shifted subsequent
vector numbers by two. See the final one-based indices in
[oracle/vectors.json](oracle/vectors.json) and the recorded
[results](evidence.json).

| Mutation | Evidence of refusal |
|---|---|
| m1 | UTF-8 tail rows 233 and 242 |
| m2 | Environment row 86 |
| m3 | Stop reason row 210 |
| m4 | Dot-file path row 283 and complete lease row 306 |
| m5 | Expiry threshold case 4 and complete lease row 306 |
| m6 | Multiline lease diagnostic case 4 |
| m7 | First out-of-range PID at row 273, with the auditor's input at 274 |
| m8 | Last whole second of the reaping deadline |
| m9 | Fractional second rejection in step reentry case 1 |

All 27 named edits were refused. The 96 sampled edits are a separate
experiment and can overlap the named edits.

### Cleanup after the bypass check

The first clean run reached all nine edits, then reported
`inconclusive bypass failure_text`. Skipping the formatter made the
test panic. The lease destructor tried to render the prior expiry
again during unwinding and the process aborted. After the last cleanup
completion the driver now returns directly for Drop. The witness still
requires the original expiry and missing-parent texts. A repeat of
`bash check.sh bypass` refused all 23 entries with ordinary test
failures. The gate still requires the selected skip marker and a failed
test. Aborts do not count.

The full rerun at ede97c054 recorded 399 fixed Rust results, 278 Wasm
comparisons, 60 tests per arm, all 27 refused faults, 15 million
generated comparisons and 23 refused bypasses. The selected original
tests passed 12/13 in both the stock and adapter builds. Both failed
at process_tests.rs:314 on Darwin. The full command exits 1. The port
retains the three test rows and both partial rows. The lease row has
three-arm differential and mutation evidence again. No dependent was
found by Cargo metadata, so there is no rung 3 claim.

The separate lead check used the earlier 97c891a5a snapshot. The
combined adapter passed 19/19 cases and both contracts. The aggregate
exited 1 on the inconclusive process bypass. The corrected rerun
covered the full process group only. See research.md for the results.
