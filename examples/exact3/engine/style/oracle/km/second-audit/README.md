# kmutate reports, second audit pass

All reports are from compiler 335a4d45 and are kept with that pin. No
style implementation file changed under 3214567e, so none was rerun
(Update 7 re-sweeps only edited files). Each was run in a frozen copy of
this directory with this command:

    kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm' --seed 2 --max 60 --jobs 3 --timeout 600

The command joins the copy, builds development Wasm with Lean and runs
the private tests and the committed vectors in Node.

| Sweep | Files | Seeded | Refused | Survived |
| --- | --- | ---: | ---: | ---: |
| 1 | all seven implementation files | 420 | 399 | 21 |
| 2 | table, after es_parse took over serde_json Value's rules | 60 | 58 | 2 |
| 3 | table, after the two survivors got tests | 60 | 60 | 0 |

Every survivor has a vector or test written after the sweep and
confirmed refused, or a line in ../../../mutation-survivors.tsv. Line
numbers refer to the file as it was when that sweep ran.
