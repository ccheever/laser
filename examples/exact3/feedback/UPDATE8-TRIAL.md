# Update 8 compiler trial

## What builds

| Request | Trial | Open seams | Rust source lines | Lines with a working build on both targets | Lines still waiting for build evidence |
|---|---|---:|---:|---:|---:|
| 25 Persistent owners and tables | Partly | 113 | 94,529 | 16,771 | 77,758 |
| 17 Host calls | Partly | 80 | 72,242 | 0 | 72,242 |
| 14 Sum payloads | Partly | 28 | 38,869 | 0 | 38,869 |
| 16 Traits and generics | Not satisfied | 49 | 38,319 | 0 | 38,319 |
| 15 Caller-supplied operations | Partly | 54 | 33,404 | 0 | 33,404 |
| 10 Borrowed fields | Not satisfied | 17 | 31,872 | 0 | 31,872 |
| 72 Stored callables | Not satisfied | 37 | 27,665 | 0 | 27,665 |
| 05 Arena bindings | Partly | 29 | 21,380 | 0 | 21,380 |
| 65 Weak handles | Not satisfied | 1 | 906 | 0 | 906 |
| 38 Panic propagation | Not satisfied | 1 | 461 | 0 | 461 |

[observed] The trial is `ea114b5aa98ba1f8df6bd15910f314c2e783712d`.
The fleet pin is `3214567e49a7c269f30b969994aa3e2fde1541a2`. Both
use the same Lean checker. The 14 commits leave its sources unchanged.
The trial was built with `cargo build --release --bin laser` in a
separate clone. The shared compiler and pin stay in place.

[observed] At `aa4e82d684f3c2e1ef9e4f829c033dfd7fc66653` the 39
`SEAMS.tsv` files have 521 open entries. The [source join](update8/seams.tsv)
uses the [census](seam_census.py) request keys on the current open
entries. Of those, 517 have a matching [shape](seam-shapes.tsv).
Classify the new workspace object in `apple/tool` as an owner and
the two catalogue payloads and `contract/cli` terminal payload as values.
Read the first five fields where a ledger also supplies a filename.
Use `coverage.csv` source lines once per distinct Rust path per request,
including rows with other statuses while their seam is open. The ten
requests together reach **179,977 distinct lines**. Do not sum the rows.

[inferred] Credit a build only for an identified implementation on both
native64 and wasm32, allowing the port's source join or a mechanical
change to the calling convention. For 25 require every owner file named
in a row's `k_paths` to build. One owner builds directly, 19 after joining
and one after splitting a record input. The [file results](update8/owners.tsv)
cover 20 Rust rows. This measures the reach of the owner interface.
It does not implement a missing provider or finish those rows.
The remaining 137 rows have no matching owner file in their coverage.
A zero elsewhere means no demonstrated conversion of the waiting seam.
A passing reduction alone earns no lines.

[observed] The [command pairs](update8/requests.tsv) give acceptance
or the first failure for each compiler. Run from `feedback/` with
`laser` set to each binary on `PATH`, `STD` set to the checkout's `std`
and a fresh writable `OUT` per invocation. For 08 copy the `.lsrk.txt`
input into scratch under its `.lsrk` name first and use the recorded
memory bound plus an eight-second timeout. The check results include
standalone provider files and the root of each example graph.

[observed] The trial satisfies both explicit targets for `OwSnapshot`
and the plain `OrHolder` record return. The pin refuses both target flags.
The trial runs the [forwarded predicate](repro/15-forward.lsrk) and
[record input](repro/15-input.lsrk) on all three test arms and wasm32.
Both were rejected at the pin. The new check and Lean verification
also accept 36's last use, 40's reordered fields, both indexed writes
in 70 and the field edit in 71. Mixed indentation in 40 still fails.
These last reductions have no independent line assignment in the census.
