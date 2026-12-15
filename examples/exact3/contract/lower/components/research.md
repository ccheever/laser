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
