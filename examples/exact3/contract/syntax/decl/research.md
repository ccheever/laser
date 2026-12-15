# Parser experiments

The clause probe uses the pinned parser with an extra observation function in scratch to exercise a private method. It reduces each lookahead window to three token classes relative to the queried word. It compares position, match and continuation, including EOF and same-length mismatches. This projection does not test lexical spelling. The enclosing group supplies snapshot 004 and the lexer and cursor join. No direct Exact3 dependency outside the syntax crate occurs in these productions.

The named timing workload is repeated clause lookahead over the same token windows with warm buffers. Compare alternating optimized calls and report raw elapsed nanoseconds and working storage. This measures a narrow predicate, including its calling convention, and cannot establish integrated speed.

The initial 98 distinct clause windows passed on three arms. The generator originally aborted with syntax-bad-dedent on a random indentation case. The recovering lexer now preserves those token windows. The first probe also needed a documentation comment under deny(missing_docs). See oracle/baseline.txt for eight raw pairs, including warmup. The token windows occupy 256 bytes of Rust headers or 176 bytes of K words, excluding text, scratch and the parser. K was slower for all pairs. Rust reuses the parser, K initializes one inside its ABI. No replacement claim follows.
