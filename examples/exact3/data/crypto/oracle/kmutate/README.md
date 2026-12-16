# kmutate results

`F.tsv` is one `kmutate F.lsrk --root . --run 'sh oracle/kreplay.sh' --max 1000` run, which seeds every fault of all three classes. It ran on 2026-12-15 between 08:35 and 08:59 Pacific under compiler `9d7587d8` (installed at 06:14; `91ed8193` followed at 09:17 and `335a4d45` at 11:44).

`F.r2.tsv` re-seeds only the survivors of `F.tsv` against the current tests, with `kmutate`'s own fault generator (`../resurvive.py`). It ran at 13:46 under `335a4d45`. Every fault still listed as SURVIVED has a line in `../../mutation-survivors.tsv`.

Columns: file, line, fault class (1 conditions, 2 arithmetic, 3 constants), text before, text after, result, seconds, source line.
