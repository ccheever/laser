<a id="fire"></a>

# Laser

A small systems language for code that agents write and machines check. It has one question: **can this `assert` fail?**

You write the plain program with ordinary checks. A law that says what should hold, or a faster body for a loop, stands beside it and can be taken away again without changing an answer.

```
sum Fault: Full
record Ring: items: u32[4], from, len: u32

fn push(edit r: Ring, x: u32) or Fault:
	if r.len == 4: return Fault.Full
	r.items[r.from + r.len] = x                         // a mistake: this has to go round
	r.len += 1

law push_adds_at_the_end(edit r: Ring, x: u32):         // is given anything at all
	if r.from >= 4 or r.len >= 4: return                // there are no such rings
	let n = r.len
	let _ = push(edit r, x) else: assert false
	assert r.len == n + 1 and r.items[(r.from + n) % 4] == x
```

`python3 -B r/laser.py ask ring.lsr` runs the law with input after input and shows the smallest one that breaks it:

```
push_adds_at_the_end: there is no such element, ring.lsr:6 (14 runs, 0.000 s)
  r = Ring(items: [0, 0, 0, 0], from: 1, len: 3)
  x = 0
  in push, called at ring.lsr:19
```

With `(r.from + r.len) % 4` in that line, `check` says `push_adds_at_the_end: proved`, for every ring and every `x`. `build ring.lsr -o ring.c` writes C, or a library with what C, Rust or JavaScript need to call it. The checks stay in what ships.

## Start here

- **To write it:** [the language in one page](r/README.md), with guides beside it.
- **To change a program:** [this short page](r/guide/changing.md).
- **Why it is as it is:** [LLP 0068](llp/0068-laser-s.rfc.md), and [how it gets better](llp/0068.013-getting-better.rfc.md): its goals with a number for each, and the rules for adding something.

You need Python 3.9 or newer and Clang. Proofs take the prover that comes with [Kani](https://model-checking.github.io/kani/) (`cargo install kani-verifier`, then `cargo kani setup`). Faster bodies for loops take Lean, for the checker in `r/blocks`.

## How far it is

It is an experiment, and it changes without notice. Nothing ships with it yet.

- **It is being used for something large:** the runtime of a JavaScript engine is moving from C to Laser, [piece by piece](llp/0068.026-ibex-6s-pure-laser.rfc.md). What the authors stumble over [becomes the next change](llp/0068.029-what-nobody-notices.research.md).
- **Plain programs are quick.** Twelve of them took [0.89 to 0.93 of the time of Rust](llp/0068.007-plain-code-is-fast.rfc.md#part-2), on 23 December 2026.
- **Not shown:** that a whole engine in Laser runs within 2 % of equally well-built C. That is the goal, and pieces of it are there.
- **Not shown either:** that agents need fewer tokens with it than with Rust. [The test](llp/0068-laser-s.rfc.md#the-test) for that is written down and hasn't been run.

## What lies where

| | |
|---|---|
| `r/` | the compiler, its library, the guides and the tests |
| `one/` | programs and measurements that decisions rest on |
| `editors/` | colors for Vim and VS Code |
| `llp/` | why things are as they are. [What an LLP is](https://github.com/ccheever/llp) |
| `issues/`, `rules/`, `scripts/` | open problems, how we work, and `npm run check` |

**Names.** Documents from before 29 December 2026 call this language Laser S, and files with its code ended in `.lsrr`. Laser K, which stood here until then, is at the tag `archive/k-2026-12-29`, and the first Laser at `archive/v0-2026-12-11`. Older LLPs point at files that only exist there. The name stands for the beam of light and for the sailing dinghy.
