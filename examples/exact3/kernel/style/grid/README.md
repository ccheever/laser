# Grid tracks and placement

Run ./check.sh here using the [parent](../README.md) environment.
See the [call contracts](NOTES.md) and [file ledger](coverage.csv).
From the parent, repeat the following for each source listed in
SOURCES.txt to exercise extra changes.

```
kmutate grid/placement.lsrk --root . --run 'python3 -B grid/oracle/run.py'
```

The placement reader consumes raw UTF-8. It skips whitespace
and comments, decodes CSS escapes and parses line numbers, names
and spans. K handles default ends and canonical serialization.
The flow and item alignment readers share the name scanner.

Track lists are tokenized by cssparser in the Rust bridge. K
classifies decoded token names, parses lists and named boundaries,
counts repeats, validates sizing combinations and writes scalar
lengths. A rem or math request carries the original CSS range
to the calculation reader. The host constructs the public Rust
values. It retains list punctuation, checks already constructed
Rust templates, dispatches row writes and manages the Wasm link.
Neither hashed input is overwritten. The disposable crate selects
k_grid.rs and grid/k_parse.rs for its integrated modules.

The native differential compares authored and canonical track
lists with the stock entry points, including the names and
canonical text of each math request. The fixed K replay checks
normalized track events and the separate UTF-8 readers. The
integrated example also compares final template CSS. The token
transport and typed adapters use 260 Rust lines. Fixed and
generated oracle examples and shared helpers use 651 more.
Scaffolding is excluded from the ledger.

With the same CARGO_TARGET_DIR after a group check, run
`python3 -B extra/run.py` from this directory for all five-part
combinations of 18 short fragments. This optional Rust oracle
adds 59 lines. It compares raw placement, canonical output, words,
identifier validity and identifier serialization with the stock
parser using the same compiled bindings.

Run `python3 -B extra/progress.py` in the same environment to
reproduce the three stalls as wrong cursor values. It runs
the single progress probe so each change fails before the next
loop can consume a non-advancing index.
