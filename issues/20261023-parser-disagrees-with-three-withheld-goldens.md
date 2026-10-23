# Parser disagrees with three withheld goldens under Pilot and native

**Status:** Open
**Systems:** Compiler,Pilot
**Author:** Codex
**Date:** 2026-10-23

[observed] Build 1 step 3, 2026-10-23: both native emitters match all 40 public
parser goldens and seven of ten withheld goldens. Pilot prints exactly the
same bytes as both emitters for the three withheld mismatches. The defects
are in `ladder/04-parser/laser/parser.lsr`, rather than native lowering:

- `e09_reserved_value`: `keyword_error` describes `when` as "it is a keyword"
  instead of the oracle's "it shapes an expression", and its ending differs.
- `e13_list_missing_comma`: the error uses "in the list, found `2`" instead
  of "in a list, found number 2".
- `e17_depth`: a long left-associative addition chain succeeds. The author
  increments `p.depth` around recursive unary parsing, which does not count
  the operations in that chain. The oracle refuses more than 100 operations.

Reproduce with `LEXER_INPUT="$PWD/ladder/04-parser/fixtures/withheld/<name>.exact"
./target/debug/laser run ladder/04-parser/laser`, then compare stdout with the
matching `.json`. The C and Rust binaries from `laser build --target native`
produce the same mismatch. Goldens and the fresh author's source are unchanged.
