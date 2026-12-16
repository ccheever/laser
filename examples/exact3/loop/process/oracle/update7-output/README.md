# Output seam sweep (compiler 3214567e)

Adopting `../../shared/process_output.lsrk` changed two K files, so only
they were swept again: 40 faults each, seed 53, two jobs, with the
`fault` stage of `check.sh` (every Rust vector and K test on three arms).
The scratch root held `types.lsrk`, `shared/process_output.lsrk` and a
copy of `process/`.

| File | Seeded | Refused at once | Refused by added tests | Equivalent |
|---|---:|---:|---:|---:|
| policy.lsrk | 40 | 40 | 0 | 0 |
| run.lsrk | 40 | 36 | 3 | 1 |

- run 72 (`phase==145` to `!=`): every run vector now requires the signal
  registrations to be released once (`lo_process_test_run`, code 19).
- run 129 (`value!=0` to `true`): `test_lo_process_exit_poll`.
- run 183 (`n<dst.len` to `true`): `test_lo_process_lossy_short`.
- run 28 (`src.len>3` to `false`): equivalent, the line in
  `../../mutation-survivors.tsv` (it was line 26 before the Output row).

`manifest.json` names the inputs of the swept snapshot; `recheck.json`
names the inputs of the recheck on the final tree. The run.lsrk and
policy.lsrk results of `../update7` are superseded by this sweep; its
other four files (lease, host, reap, step) are unchanged since.
