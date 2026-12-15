# Calculation trees and comparisons

Use ./check.sh in this directory with the [parent](../README.md)
environment. The group [ledger](coverage.csv) distinguishes each
K operation from the parts still implemented in Rust. The
[entry points](NOTES.md) specify the caller-owned slices, cursors
and retries. For mutation sweeps run this command from the parent
for each file in SOURCES.txt.

```
kmutate calc/syntax.lsrk --root . --run 'python3 -B calc/oracle/run.py'
```

K reads the signed decimal prefix, selects container units,
requests a typed owner parse, assigns handle numbers and decides
which indexes a release can remove. It evaluates preorder nodes
in reverse storage order so each operation still visits operands
left to right. The reductions preserve CSS comparison rules
including NaN, signed zeros and negative percentage bases.
Tests compare arithmetic NaNs by class and other results by bits.
The raw wire round trip retains the original binary64 payload.
K controls node and authored limits, presence tags and cursor
progress and emits raw trees and fallback entries.

Rust holds the public Node and Comparison objects and the
generic hash table, dispatches environment requests, tokenizes
and parses expressions, controls substitution and canonical
reparse and supplies the remaining simplification and CSS.
The adapter chooses separate paths for the modified parse and
wire modules in the disposable build. The schema digest reads
the original files in both builds. Verification includes skipping
each K binding used in the compiled Rust and in overlay.py.

The fixed and generated comparisons use 506 Rust source lines
including the observer template. The two Rust adapter files
have 200 lines and overlay.py includes further inline forwarding
code. These scaffolding files and the Python harness are excluded
from the port ledger.

After the group check run `python3 -B extra/run.py` from this
directory with the same CARGO_TARGET_DIR for a separate million
expression comparison. Its 114-line Rust example uses the stock
observer and the K static library. It also checks a million
narrowings and rem literals. The example compares non-NaNs by
bits, including both signed zeros, and NaNs by class.
