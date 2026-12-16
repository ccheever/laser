# Update 7 mutation sweep (second audit)

Compiler `3214567e49a7c269f30b969994aa3e2fde1541a2`. The five K files
whose text changed after the Update 6 sweep, or that the second audit
named (reap for a9, step for a7), were swept with 40 faults each, seed 47,
two jobs. The command replays every committed Rust vector and every K
test through K on native O3, ASan/UBSan and Pilot. It is the `fault`
stage of `check.sh`; no Rust is rebuilt for a fault.

```sh
# in a scratch directory holding ../types.lsrk beside a copy of process/
kmutate process/run.lsrk --root . --run 'cd process && bash check.sh fault' --max 40 --jobs 2 --seed 47 --timeout 900
python3 -B oracle/recheck.py update7      # in this directory, after adding tests
python3 -B oracle/sweeps.py verify        # says whether each recorded result still holds
```

| File | Seeded | Refused at once | Refused by added vectors or tests | Equivalent |
|---|---:|---:|---:|---:|
| run.lsrk | 40 | 37 | 2 | 1 |
| lease.lsrk | 40 | 31 | 8 | 1 |
| host.lsrk | 40 | 40 | 0 | 0 |
| reap.lsrk | 40 | 37 | 3 | 0 |
| step.lsrk | 40 | 37 | 3 | 0 |

`manifest.json` holds the hashes of every input the sweep command read,
taken from the swept snapshot (6f8d8d5030's parent, fb8c23f92f). After the
sweep only tests, vectors and `oracle/check.py` changed; the five K files
are byte-equal to the swept text. `recheck.json` applies each survivor again
to the final tree, records the test that now fails on all three arms, and
records its own input hashes. `check.sh` reports both under `sweeps` in
`evidence.json`: `swept_k_unchanged` and `recheck_current` are true.

How each survivor was refused:

- lease 53, 95, 105, 108, 165, 349: each mutant library was linked to a
  scratch harness with serde_json 1.0.157 and fed one million edited holder
  documents. The first differing documents became Rust-captured vectors
  (rows 464 to 475 of `../vectors.json`). The same harness on the unmutated
  library gives 0 differences in 4 million documents.
- lease 353: K's own storage refusal text, code 50, is pinned
  (`test_lo_process_holder_storage_text`). Rust has no such case.
- lease 391: the 128-byte reserve after a quoted string is tested at 127
  and 128 bytes left (`test_lo_process_holder_error_reserve`).
- reap 38: `test_lo_process_lossy_identity_end`. reap 142 (two faults):
  `test_lo_process_reap_timeout_capacity`, at the u32 boundary and on a
  second shortfall.
- run 69: every log the host opens must be closed by K's cleanup, checked
  in each run vector. run 88: `test_lo_process_cpu_ms_rounding` (div_ceil).
- step 33, 36, 40: `test_lo_process_step_guards`.
- Equivalent (lines in `../../mutation-survivors.tsv`): run 26, lease 89.

Files not swept here keep their earlier results under `../update6`,
`../audit` and `../steer`, each with the compiler it ran on. Their K text
is unchanged since; the compiler is not.
