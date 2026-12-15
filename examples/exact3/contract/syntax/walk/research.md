# Contract syntax traversal study

The first slice used 39 binder observations from the two inline walk
fixtures. The three distinct sizes matched on the optimized, forced-check
and Pilot builds. Lean retained all five checks. The representation
preserves empty range IDs separately from absent names. No allocation
is needed for this query. Rust still selected the binders in this slice.
The baseline protocol is in README.md.

## Walk

The K cursors keep names and slots separate. Repeated spelling cannot
identify a unique AST field. Three-arm replay matched 13 trees, including
the two walk test inputs. Both original Rust suites in the scratch workspace
passed through the walk adapter (167 syntax and one validate). The first
adapter materializes the K result to bridge disjoint Rust references.
The native Rust reference stays lazy.

[Paired times](oracle/bench.txt) show a slower K traversal in all nine
pairs on the shared machine. Each arm folds the line numbers of the
same prebuilt 11 nodes. K crosses the ABI and fills a result slice. It
uses 128 bytes of scratch and output and 1,251 bytes of projected input.
Rust's iterator header alone uses 24 bytes, excluding its allocated stack
and the AST. These storage counts do not measure peak RSS. No parity or
shipping claim follows. Reproduce with `./check.sh bench`.
