# kmutate reports, second audit pass

All reports are from compiler 335a4d45. Each was run in a frozen copy of
this directory with this command:

    kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm' --seed 2 --max 60 --jobs 3 --timeout 600

The fourth sweep used `--seed 3 --max 120`. The command joins the copy,
builds development Wasm with Lean and runs the private tests and the
committed vectors in Node.

| Sweep | Files | Seeded | Refused | Timed out | Survived |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | all nine implementation files | 513 | 464 | 0 | 49 |
| 2 | manifest, cargo and process after the string writer and the reply rule | 180 | 167 | 0 | 13 |
| 3 | manifest after the full patch writer | 60 | 56 | 2 | 2 |
| 4 | manifest, seed 3 | 120 | 106 | 4 | 10 |

A timeout is a mutant whose walk never ends, so the check does not accept
it. Every survivor has a vector or test written after the sweep and
confirmed refused, or a line in ../../../mutation-survivors.tsv. The
confirmed edits are also in ../../mutations.txt, and the full check
requires each to fail native replay and development Wasm. Line numbers
refer to the file as it was when that sweep ran.
