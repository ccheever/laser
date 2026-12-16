# kmutate reports, second audit pass

Sweeps 1 to 4 are from compiler 335a4d45 and sweep 5 is from 3214567e.
The earlier results are kept with the pin they ran under. Each was run in a frozen copy of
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
| 5 | cargo and manifest after the 007 reader and the refusal texts, compiler 3214567e, `--jobs 2` | 120 | 113 | 0 | 7 |

A timeout is a mutant whose walk never ends, so the check does not accept
it. Every survivor has a vector or test written after the sweep and
confirmed refused, or a line in ../../../mutation-survivors.tsv. The
confirmed edits are also in ../../mutations.txt, and the full check
requires each to fail native replay and development Wasm. Line numbers
refer to the file as it was when that sweep ran.

Sweep 5 names its inputs in sweep5/inputs.sha256: the compiler pin and
the SHA-256 of every joined source, the private tests, the vectors, the
mutate script and the order file, exactly as the frozen copy held them.
The K files there equal commit 6916c784d9. The tests and vectors equal
commit dc556fe8a2. Of the seven survivors, five got a test or vector
(test_ec_cargo_error_room, test_ec_hex_upper_room, the U+001F patch
vector and the lossy vectors), each confirmed refused by a directed edit.
The other two are rows in the survivors file. No implementation file
changed after sweep 5. vendor/num/text.lsrk changed only in the F4
literal, which sits in a branch the carrier never reaches. The other
seven implementation files are unchanged since sweeps 1 and 2, so their
335a4d45 results stand and were not rerun.
