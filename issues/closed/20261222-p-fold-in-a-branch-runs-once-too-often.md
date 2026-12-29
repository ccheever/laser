# P runs a fold once too often when the rest of its block can fall through

**Status:** Closed
**Resolution:** Repaired on research/laser-p-progress at cecfa67586: P refuses such a fold and says how to rewrite it
**Systems:** Compiler
**Author:** Claude
**Date:** 2026-12-22

[observed] P accepts this program and returns 7. By its text it should
return 0, because the loop always reaches its end with `s == 4`.

```lsrp
//? nested [0] => [0]
fn nested(x: u32) -> u32 {
    if x == 0 {
        fold i in 0..4 with s: u32 = 0 {
            if i < 4 { next(s +% 1) }
            return 7
        }
        if s != 4 { return 10 }
    }
    return 0
}
```

`python3 -B p/laser.py check` says `checked 1 definitions`, and `run`
gives `result 7`. With the loop in a function of its own, the answer is 0.
Tried on `research/laser-p-progress` at `7d86df8346`.

[observed] The cause is `fold()` in `o2/src/syntax.rs` of the pinned core
compiler (`0d48858c3c`). It puts `if i == end { rest of the block }` in
front of the loop body and takes for granted that the rest leaves the
function. Inside an `if` the rest can fall through. Then the body runs
once more with `i == end`.

[observed] The `if` is not needed. P refuses a function that can end
without returning a value, unless a `fold` hides it. It accepts this one
and returns 7. (Reported by the session that wrote the repair, and
reproduced.)

```lsrp
//? forgets [0] => [7]
fn forgets(x: u32) -> u32 {
    fold i in 0..4 with s: u32 = 0 {
        if i < 4 { next(s +% 1) }
        return 7
    }
    if s != 4 { return 10 }
}
```

[observed] In ordinary code the bounds check refuses the program, so
nothing wrong is built, but the message blames the wrong thing. While
writing our SQL database's storage engine, an agent met this four times in two
functions (December 20, 22:48, and December 21, 00:44). For
`fold i in 0..4088`, P said `cannot establish read a[(i + 8)]` for an
array of 4,096. The agent moved the loop into a helper each time. An
author in the signals trial met it as well
(`p/freeze/signals-p/attempts/01-nested.lsrp`).

[inferred] The small repair is to refuse a `fold` whose rest can fall
through, and to say that the loop needs a function of its own. The full
repair is to leave the loop there and go on after the enclosing block.

[observed] The small repair is in `research/laser-p-progress` since
`cecfa67586`, with tests in `p/fold/test.py`. A checkout needs
`python3 -B p/bootstrap.py` before it works. P then refuses both programs
above, and says to return on every path or to move the loop into a
function of its own.

Found by comparing versions of real edits (LLP 0064, stage 1): the proof
said that two versions were the same, and running them said they were not.
