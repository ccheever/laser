# One checked program

**Keep today's compiler. Test this middle further.** I kept the S parser and allocation cache. One elaboration emits typed operations, guards, short-circuit branches, owner moves and drops. Both C and the proof read those operations. The proof inlines callees, checks progress and inductive invariants, and refutes linear integer constraints with guarded array facts. Both provers closed first match or absence (including duplicates) and ordered insertion by shifting an arbitrary sorted prefix. No length cutoff. These laws cover different parts of the table problem individually, without table construction, failure handling or sum. The annotated find has precisely the executable body of the plain program.

<!-- results -->

| CPU ms | trios | today | repeat | slice | repeat/today | slice/today |
|---|---:|---:|---:|---:|---:|---:|
| build search | 12 | 252.6 | 248.8 | 141.7 | 0.9809 [0.9534, 1.031] | 0.5709 [0.5245, 0.5982] |
| build split | 12 | 293.2 | 289.3 | 179.6 | 1.003 [0.9651, 1.019] | 0.5852 [0.569, 0.6203] |
| prove insert (1 open) | 3 | 67,223 | 64,166 | 248 | — | — |
| prove lookup | 6 | 7,213 | 7,226 | 81.68 | 0.998 [0.9721, 1.021] | 0.01125 [0.01076, 0.01192] |
| run search | 72 | 0.6692 | 0.6591 | 0.6819 | 0.9931 [0.9645, 1.009] | 1.015 [0.9954, 1.039] |
| run split | 72 | 0.8813 | 0.8809 | 0.9254 | 0.9995 [0.9954, 1.003] | 1.051 [1.047, 1.054] |

<!-- end results -->

The first search missed at 1.179× vs 1.012 control. A carry test alone missed at 1.345× vs 0.999. Now a previous subtraction suggests an optional ceiling b. If x ≤ b and y ≤ b−x the sum fits. Otherwise still check the carry. Any b of that width works, even stale. Clang folds away the extra branch on the midpoint. Both final runs meet 1.10×, though split loses 5%. No speed win established.

For search + split + lookup the review surface is **6,361 / 6,361 / 1,499** lines (whole touched files 12,496 / 12,496 / 1,549). Complete entered Python functions, module code and full runtime headers, minus blank and comment lines, including reuse. This is a proxy. It charges unrelated branches, misses unexecuted paths, excludes Python, Clang, CBMC and system libraries, and compares radically different feature coverage.

CPU medians, paired ratios and 95% bootstrap intervals. Rotate order with fresh controls, resample whole layouts for runs. Fresh CLI to dylib includes Clang -O3. Proof from empty cache uses today's unbounded stage alone, one solver at a time. Insertion shows time to outcome. One of six baseline runs exceeded the 10 s per-question limit (5/6 closed, slice 3/3), so no speed ratio. The 30-minute break test is running. Raw data in [evidence/](evidence/), method in [RUN.md](RUN.md).

Native tests passed with 19 expected stops including forced allocation failure, and 50,000 randomized sanitizer cases on this revision. Only typed constants among nine saved regressions compile. The rest are unsupported. Of 228 edits (including a comment), 17 still closed and survived small native exhaustions. This does not establish the front end, memory model or code generator correct. Untested for adoption are fast blocks and registers, full loans, floats, threads, JS, disk/scale, other targets, agent effort and Rust. No switch without those comparisons.
