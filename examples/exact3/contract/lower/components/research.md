# Component experiments

The baseline is definition_names. Alternate order for eight pairs of
100,000 calls. Sample zero warms both. Record wall nanoseconds, number
and cumulative requested bytes of Rust allocator calls and output lengths.
Both sides return owned UTF-8. The K arm includes the generated ABI,
an upper-bound buffer and output validation. It uses no internal heap.
The Rust arm uses the original ContextKey implementation compiled at -O.
Allocation instrumentation is inside both timed loops. This measures one
boundary, with no gate or claim about whole-program performance.

[Observed](oracle/bench.txt) on the lane host, K used 100,000 host
allocations and 1,500,000 requested bytes per sample. Rust used 162,500
and 1,862,500 respectively. The first warm pair was 5.12 ms versus 5.06 ms.
Shared host noise, atomic allocator counters and different reserve
strategies limit interpretation.

The first replay failed with LSR0105 and LSR1003 on a shared take at
the mutable name destination. Using take_mut fixed the loan. Initial
Wasm output on Linux was "clang: error: unable to execute command:
posix_spawn failed: No such file or directory". The scratch PATH now
supplies the versioned linker name for the pinned Rust wasm-ld.

## Graph and admission

A FIFO reserves one entry per reached vertex. One edge to an undeclared
name still contributes a count. For pruning, each layer uses only
children admitted at strictly smaller depths. A dropped non-leaf can
never be an inline helper. Refusing all vertices still unassigned after
16 layers therefore removes both cycles and their dependents. Rust
supplies the syntax walk. Generated chain, cycle and seeded graphs
compare every output ordinal. In the first projection build E0599
reported no method len on Anatomy. The adapter now borrows is_empty.

The initial overlay removed nearby helper definitions along with the
two graph functions. The build returned E0425 for extra_framed_reads,
split_action_arg, reachable_component_use_counts and collect_expr_idents.
Replacing the second function before inserting the new pair fixed the
staging bug. All 205 nonignored tests reached a build with six distinct
K calls observed across the suite. The default run ignored three tests.

One preparation call takes declaration-order candidate facts, dense
source spans and responses from the expanded style checker. K owns the
counts threshold, depth budget, lazy fold decision for the work meter,
span index, refusal mask and ranking of the two largest specializations.
The diagnostic coordinates and current file's design stay with the
provider. Syntax expansion, literals and style checks still run in Rust.
The oracle sends the full checked inputs of all five tests through their
generation-local projection. The work and design rows in vectors.tsv
retain human-readable Rust output next to the machine replay rows.
