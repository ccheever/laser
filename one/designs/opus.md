# Result: no, I would not switch

2026-12-23, 19:53 to 21:36, machine at a load of 60 to 280. The slice is in `s2/`: S to a small *core*, and C, runs, proofs and blocks read only that. It compiles all twelve programs of `one/plain/s`, proves `one/laws/table.lsrr` for every length, and proves three blocks with Arm64 instructions with the same prover.

## Why not

DESIGN.md said before any code: one program where C and the prover disagree about the source, and the idea is refuted. **I found one after about ten minutes of real attack.** In

    return sum(xs[0..<2], less(edit xs))        (less empties the list)

my reader checked the piece, ran `less`, then used the piece. **The prover said "proved", my walk answers 2, and the finished program dies (signal 5).** `xs[1] += less(edit xs)` even writes there. So one reader does not make "proved" safe: both sides were wrong together, and "a wrong proof can never break memory" in my DESIGN.md is false.

A second hole was in the prover alone: a fact that calls `first(xs)` taught it that `xs` isn't empty. **Five functions that stop for an empty list, or don't give what they promise, were "proved".** That counts against the slice and not the idea, but it is just what MISTAKES.md calls "a rule assumed something".

Today's compiler refuses the first program and leaves all of the second kind open. Both are in `s2/tests/caught/`. I found both by thinking, and none of my random tests had seen them: 72,000 calls, 40,000 terms, some 20 seeds of random programs.

## Numbers

Control = today's compiler or its library a second time, in turns.

| | control | new | today |
| --- | --- | --- | --- |
| time of the twelve programs, 4 code layouts, geometric mean | 1.001 | **0.969** | 1 |
| worst one (tree; single layouts up to 1.26, control up to 1.21) | 1.04 | 1.10 | 1 |
| S to C, CPU, four files | 0.96 to 1.02 | **0.38 to 0.41** | 100 to 135 ms |
| S to a library, CPU, two files | 0.98 to 0.99 | 0.51 to 0.60 | 291 to 445 ms |
| `table.lsrr` from nothing, CPU, 3 rounds | 161 to 163 s | **15 to 17 s** | 160 to 164 s |
| the same, on the clock | 22 to 40 s | 26 to 34 s | 22 to 27 s |
| one block with 16 lanes, proof, CPU | | **3.4 s** | 0.1 s for the whole build |
| lines that have to be right | | 3,171 | 11,268 under `stops.py` and `body.py`, for all of the language |

By my own five criteria: programs, compile time and prover pass (1, 2, 3). Size fails (4: I allowed 2,000 lines). The idea fails (5).
Compile times flatter me: today's compiler also looks for blocks of its own and knows the whole language. Its `check` may also do more than prove. The line counts aren't like for like either.

## After the repairs

- A line that holds a place in a list can't change that list. And the walk now asks at each use of an element whether it is still there. With the careless reader put back, all four bad programs are open. For `table.lsrr` that costs no question more.
- What a called function needs is now a part of the fact. A "proved" names what it stands on if that is open or wasn't looked at.
- A new test for just this (`teach.py`): 4 wrong "proved" in 180 programs before the repair, 0 in 540 after. 22 planted mistakes in `table.lsrr`: all open now. At first an endless loop was "proved", and on two the prover crashed.
- 15 wrong blocks: none believed (one only because of a crash). 2,320 spoiled SAT proofs: none accepted. Sanitizers: clean.

The repairs show that this can be mended. They don't show that there is no third hole: I had two in my first half hour.

## What got worse

- Proofs of blocks: some 30 times the CPU of a whole build today.
- `put` needs one question of several seconds. With 8 s for each and a busy machine it stays open.
- What has to be believed is my own Python for simplifying and for putting numbers in, instead of CBMC, which others have tested for years. Only the last step, SAT, has a checked proof.
- My blocks for `count` and `mask` take 2 to 2.5 times as long as the plain loop that Clang turns into lanes itself. Being proved doesn't make a block faster.

## What I would take into today's compiler

1. At each use of an element the prover asks again whether it is there, whatever the reader checked before.
2. The walk with known numbers runs the program. Random programs through it and through the finished C test the prover's reading itself.
3. One table for each operation on words (number, C, gates), with a test of the columns against each other.
4. `teach.py`. And for any test: does it find the last known mistake if one puts it back?

To switch I would want two or three strangers attacking the repaired core for a day without a false "proved", and the rest of the language in it.

## Not looked at

`assert each …` in a program that ships (my C writer breaks off there), floats, sums with parts, generics, lists of lists, texts as values, threads, waiting, JS and Wasm, register-level blocks, `ask`, guessed facts, other processors, tokens an agent spends. Of MISTAKES.md I tried the first group, held pieces, a list lent twice, C names and a leak, not the rest. I didn't attack today's compiler for the same half hour, so "today gets both right" is about my programs only.

## Rules I didn't keep

Once I ran a command without `TMPDIR`: some files went to the system's folder for temporary files, and I removed them. For some minutes my tests had more than six processes. Twice I ended runs by the name of my scripts instead of the process number. At the end I ran `git status` once, which only reads.
