# Before growing memory and floats were designed

What LLP 0068.002 and 0068.003 stand on, measured on 2026-12-22 on an Arm64 Mac with a load of about 40.

- `clang -O3 -c grow.c -o grow.o && ar rcs libgrow.a grow.o && rustc -C opt-level=3 grow.rs -L . -l static=grow && ./grow`: a list in C against `Vec`.
- `clang -O3 -ffp-contract=on fma.c && ./a.out`, and with `off`: what becomes of `a * b + c`.
- `cbmc floats.c --function NAME --no-standard-checks --sat-solver cadical`: what the prover can say about floats. The ones named FALSE have to fail.
  `parts` and `mono` had no answer after 60 s.
- `cbmc elements.c --function NAME …` the same way: what the prover can do with a fact about every element of a list. Written after the panel's review.

- `python3 -B ../../r/laser.py build list.lsrr -o list.c`, then `clang -O3 -c list.c -I ../../r -o list.o && ar rcs liblist.a list.o && rustc -C opt-level=3 vec.rs -L . -l static=list && ./vec`:
  the lists that came of it, against `Vec`. The rounds behind the table in LLP 0068.002 are in `raw/lists.csv`. `cut` with numbers misses the rule.

`old-memory.txt` is the list of wrong and right programs from before the review, and `old-memory-2.txt` what the review added. Both are from before any code.
