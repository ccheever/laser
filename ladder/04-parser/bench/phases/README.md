# Two-phase measurement (Build 4, retrospective 2's Grok proposal)

Both programs are split with `PHASE=parse` (parse to a retained AST, print
nothing), the Laser arm also with `PHASE=value` (build the intermediate JSON
value tree, print nothing); the default is the full dump. The patches apply
to `ladder/04-parser/laser` and `ladder/04-parser/tools/exprdump.rs`. Measured
with `/usr/bin/time -l` (user+sys, maximum resident set), 3 runs each, same
minute, 2026-10-23 late evening, toolchain main 7f0848a, C emitter.

| Phase | Incumbent (exprdump, retains an AST) | Laser arm, native C |
|---|---|---|
| parse to retained AST | 140–150 ms, 44 MB | 180–190 ms, 50 MB |
| + intermediate `Value` tree | (none; it streams from the AST) | 350–370 ms, 191 MB |
| full dump | 410–440 ms, 99 MB | 490–520 ms, 208 MB |

The retained-value phase is within 1.3× on CPU and 1.13× on memory of the
incumbent's; the intermediate value tree costs about 170 ms and 140 MB and the
serialization of it about 150 ms more. The fresh Rust arm (170 ms, 65 MB
full) streams and retains nothing comparable.
