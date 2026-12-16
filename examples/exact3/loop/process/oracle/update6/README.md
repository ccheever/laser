# Update 6 mutation checks

K pin 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. Each TSV records
eight seed-31 mutations on the current text of one edited implementation
file. The first launch sample, before the pin-file fallback and binary
flags, is in 2d16b4d058. This directory uses the replacement sample.

| File | Immediate refusals | Refused by added cases | Equivalent |
|---|---:|---:|---:|
| config_error.lsrk | 8 | 0 | 0 |
| configuration.lsrk | 6 | 2 | 0 |
| host.lsrk | 8 | 0 | 0 |
| launch.lsrk | 6 | 2 | 0 |
| lease.lsrk | 7 | 0 | 1 |

The extra cases check raw and lossy path material, frame growth, a
request repeated before the second registration completes and a new
request after partial rollback. The control passed 72 tests per arm.
See [recheck.json](recheck.json) for the failing tests and
[the equivalent edit](../../mutation-survivors.tsv) for the guard at
224 bytes. No sample timed out.

Run the following in a disposable directory containing the group's
process/ and its sibling types.lsrk after loading the lane environment.
The parent has to be copied for the shared record imports.

```sh
kmutate process/launch.lsrk --root . --run 'cd process && bash check.sh fault' --max 8 --seed 31
cd process
python3 -B oracle/recheck.py update6
```

The replay uses the expanded cases, so an original survivor can now
fail during sampling. The generator and full check compare the single
debug_table.lsrk constant byte for byte with pinned Rust over the
non-ASCII scalars. Snapshot files are checked against the original
base sources. Neither is an authored implementation in this sample.

The previous samples remain under oracle/audit at
91ed8193ec878057442a32463ff2c33e4a7b57be and oracle/steer at
9d7587d8ff26367b49c573e7b913cfbdd79e2d64. They retain the results
for unchanged files under their original compiler pins.
