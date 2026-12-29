# What control is worth

These programs belong to [LLP 0065.002](../../llp/0065.002-maximum-control.rfc.md). They are here
to be timed. Nobody else uses them, and the tool's tests do not run them.

| | |
| --- | --- |
| `plain.lsrr`, `plain.rs` | Eight small programs as anybody would write them |
| `checked.lsrr` | As fast as I can write them in R with every check |
| `best.lsrr` | The same, with wrapping operators where nothing can overflow |
| `best.rs` | As fast as I can write them in Rust, with vector instructions by hand |
| `chosen.lsrr`, `chosen.c`, `chosen.rs` | Two loops from the middle of a JavaScript engine that somebody else chose, plain, in R and in Rust. R has no fractions, so it calls a line of C for each |
| `forms/` | What was tried by hand before anything was built: checks that are gathered, vector types, 64 turns at a time, early fetching, three ways to lay out a cell, and `guess`. `jumps`, `goto`, `hops`, `gotos` and `called` are interpreters that jump in different ways |
| `loop/` | The loop of an interpreter over a heap in bytes, in S and in two forms of C: `python3 -B loop/loop.py` ([LLP 0068.025](../../llp/0068.025-what-ibex-6s-needs.research.md)) |
| `race.c`, `race.py` | The inputs and the clock |

```
python3 -B race.py OUT.csv plain+written plain checked+written rust-best      # builds them, runs two processes
python3 -B race.py OUT.csv --read --against plain+written                     # the table again, against another version
python3 -B race.py OUT.csv --only find,count,blend,total,adds,cells,lookup,machine rust-best rust-plain plain best
python3 -B race.py OUT.csv --only run,collect --against chosen chosen rust-chosen
```

`plain+written` is `plain.lsrr` with every loop as it was written, and `plain` is what
`build` makes of it. `again` is `rust-best` a second time, or the first version if that
one does not take part. It shows how much of a difference is noise.

Each version comes in four builds, with its functions in another order. Without that,
one can win by 5% because of where its code happens to lie. The clock counts the
processor time of the thread, because other programs run on the same machine.
