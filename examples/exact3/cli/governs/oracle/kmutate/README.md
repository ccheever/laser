kmutate results for the K files edited after the review (`kmutate FILE.lsrk --root . --run 'bash oracle/kcheck.sh' --max 40 --timeout 300 --jobs 3`, seed 1), under compiler 3214567e (`laser --version`: git=3214567e49a7c269f30b969994aa3e2fde1541a2).
Each sweep ran on a copy of the crate at 51bc65875f. `path-first.*` is `path.lsrk`'s sweep before its vectors were added (at cbe8b79c54, with `--jobs 4`).

The vectors for the other files' survivors were added afterwards. `recheck.py` applies each surviving fault, at every occurrence on its line, to a copy of the crate at dcd32bc742 and runs `oracle/kcheck.sh`. `recheck.tsv` is its output. `lib.lsrk`'s lines moved up by 3 when the uncalled op 11 was removed.

Every fault in `recheck.tsv` still marked SURVIVED has a row in `../../mutation-survivors.tsv`. `cite.lsrk` and `unicode.lsrk` did not change, so their recorded results stand.
