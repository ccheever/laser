# Response to the process group audit

The audit assessed revision 0b618a2e6 with K 9d7587d8. I merged
513a16a27 and used the current lane compiler and checker, 91ed8193.
The audit did not identify a wrong K answer or an overstated Rust
replacement. It found two missing lease checks. I reproduced both
survivors with the earlier 49-test replay on all three arms before
changing the tests.

## F1 and m4 — dot-file holder path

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

## F2 and m5 — saturated lease expiry

The original saturate vector exercised the arithmetic helper. The new
lease rows drive parent creation, open, lock, clock, temporary file,
write, flush, publish, check, unlink, unlock and close. With a nonzero
clock and u64::MAX seconds the expiry must remain u64::MAX, the exact
serialized JSON must match Rust, and the lease must still be live.
A separate test drives the clock reply with a fixed lifetime of 30
seconds just below, at and just beyond the addition limit. The original
ordinary-lifetime test still checks immediately before and at expiry.

## Other review points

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

## Reproduction

Use the compiler environment, set RUST_TREE to the pinned Exact3
checkout and run `bash check.sh` in this directory. The full run
records both Rust binaries' results, including failures, in evidence.json.
The check consumes the original Rust only for its oracles and overlays.
I verified `build` and `fault` from outside a fresh checkout with
RUST_TREE, EXACT3_BASE, LANE_ROOT, CARGO_TARGET_DIR and LASER_CACHE_DIR
unset. Both commands passed. The standalone replay used all three arms.
The joined probe passed all five walks. The 15 million native comparisons
include a million generated holder paths with 23,436 missing parents.

## Additional sampling

I ran `kmutate FILE.lsrk --root . --run 'bash check.sh fault' --seed 23 --max 8`
once per implementation file, plus oracle/fixture.lsrk. The command
joins the copied sources and compares the committed vectors. The logs
in oracle/audit/ cover 96 trials. The initial samples rejected 82.
The expanded 60-test replay rejected 13 of the 14 remaining edits.
The change on commands.lsrk line 74 is equivalent because an absolute
path always begins with a slash. See mutation-survivors.tsv.

Run `python3 -B oracle/recheck.py audit` with CARGO_TARGET_DIR set to
repeat the survivor checks on a fresh copy. Each changed test result is
listed in oracle/audit/recheck.json. The added cases cover exact and
short output loans, failed growth and digest replies, parent traversal,
typed map values, invalid text recovery, PID digits and overlong replies.
The sample does not exhaust the program.
