<a id="fire"></a>

# Laser

Laser is a small systems language for code that agents write and machines check. It compiles to C, it has no garbage collector, and it can be called from C, Rust and JavaScript.

It is built around one question: **can this `assert` fail?** You write a plain program with ordinary checks, and you write down what should hold as a *law*. The tools then look for an input that breaks it, or prove that there is none.

## An example

A queue with four places, and a law about it:

```
sum Fault: Full
record Ring: items: u32[4], from, len: u32

fn push(edit r: Ring, x: u32) or Fault:
	if r.len == 4: return Fault.Full
	r.items[r.from + r.len] = x                     // a mistake: this has to go round
	r.len += 1

law push_adds_at_the_end(edit r: Ring, x: u32):
	if r.from >= 4 or r.len >= 4: return            // there are no such rings
	let n = r.len
	let _ = push(edit r, x) else: assert false
	assert r.len == n + 1 and r.items[(r.from + n) % 4] == x
```

A law looks like a function. Nobody calls it: the tools do, with anything at all for its parameters. `laser ask ring.lsr` finds the mistake in 14 runs and shows a small input that causes it:

```
push_adds_at_the_end: there is no such element, ring.lsr:6 (14 runs, 0.000 s)
  r = Ring(items: [0, 0, 0, 0], from: 2, len: 2)
  x = 0
  in push, called at ring.lsr:12
```

Now repair the line, and say what `push` expects of its callers:

```
fn push(edit r: Ring, x: u32) or Fault:
	needs r.from < 4 and r.len <= 4                 // whoever calls it makes sure of this
	if r.len == 4: return Fault.Full
	r.items[(r.from + r.len) % 4] = x
	r.len += 1
```

`laser check ring.lsr` takes a second or two and says:

```
push_adds_at_the_end: proved
1 of 1 function proved to fail no check: push
```

The first line is about every ring and every `x`. The second says that no index in `push` can be out of range and no sum can be too large, as long as callers keep to `needs`.

## What you can ask

| Command | The question |
|---|---|
| `ask` | Is there an input that breaks a law? It runs the program with many, and shows a small one that does |
| `stops` | Which checks in this function can fail, for any input at all? |
| `check` | Both together, with all that is proved |
| `doubt` | Would my laws notice a mistake? It makes small ones on purpose and lists those that no law sees |
| `show` | What became of my code: instructions, vectors, and the checks that are left |
| `time` | Is the new version faster than the old one, or is that noise? |
| `build` | A library, an object file or C, and what other languages need to call it |

You don't need a proof to run or ship a program. An open question stays on a list, and the check stays in the code: if it fails, the program stops there and says where. It never goes on with a wrong number or with memory that isn't its own. The exceptions are instructions marked `raw` and C that you call: there the tools take your word.

## What it is like to write

**Everything that can go wrong is checked:** a result that doesn't fit its type, an index, a division, two names for one place that changes. A function that can fail says so (`or Fault`), and a failure that nobody takes is refused.

**There are no lifetimes to write and nothing to free.** A list has one owner and ends with it. No record or result can hold a reference, so a tree is a list of nodes that name each other by number:

```
const NONE = 0xffffffff
record Node: first, next, value: u32
record Tree: nodes: Node[+]                         // [+] is a list that grows

fn add(edit t: Tree, parent: u32, value: u32) -> u32:
	needs parent < t.nodes.len
	let new = t.nodes.len
	t.nodes.add(Node(first: NONE, next: t.nodes[parent].first, value:))
	t.nodes[parent].first = new
	return new
```

A list may move when it grows, so a name for a place in it ends there. The compiler refuses to use it afterwards:

```
	edit root = t.nodes[0]
	t.nodes.add(Node(first: 0, value: 1))
	root.first = t.nodes.len - 1                    // root is over: what it leads to may have moved or ended
```

**The language fits on [one long page](r/README.md).** It has no traits, closures or exceptions, and no package manager. That is less for an agent to read, and it lets the tools work on the whole language.

## How it gets fast

Write the plain loop first. The compiler already turns many of them into vector code with every check kept. If one is still too slow, put a faster body beside it:

```
pub fn find(text: u8[]) -> u32:                     // the first quote, backslash or control character
	for i in 0..<text.len:
		if text[i] == '"' or text[i] == '\\' or text[i] < 32: return i
	return text.len
fast find 16:                                       // turns i to i + 15 at once
	let v = u8x16(text[i..+16])
	let hit = v.eq(u8x16('"')) | v.eq(u8x16('\\')) | v.lt(u8x16(32))
	if hit.any(): return i + hit.first()
```

**The faster body ships only if it is proved to do the same as the plain one.** Write 31 in place of 32, and `build` ships the plain loop and says why:

```
find.lsr:5 find: the plain loop ships, without blocks: differs. 16: the block goes on, and the plain loop leaves in turn i + 0
```

So the plain loop is what the function means, and you can try something daring without risking a wrong answer. You can go further down in the same way, to [Arm64 instructions that you choose yourself](r/guide/blocks.md#instructions-in-the-place-of-a-block). In the other direction, `for edit p in pixels at once:` uses [several cores](r/guide/threads.md), and the compiler refuses a loop whose answer could depend on their order.

## Calling it

Mark a function `pub` and build what the other side needs:

```sh
python3 -B r/laser.py build find.lsr -o find.dylib -o find.h    # C, and find.rs in place of find.h for Rust
python3 -B r/laser.py build find.lsr --wasm out                 # Node, Bun and browsers, with types for TypeScript
```

```js
import { find } from "./out/find.mjs"
find(new TextEncoder().encode('plain text, then a " quote'))    // 19
```

What comes in from outside is looked at first: nulls, overlaps, lengths and types.

## Try it

You need Python 3.9 or newer and Clang 18 or newer. Most of the work so far has been on Macs with Arm processors. `build` also makes libraries for [Linux and x86-64](r/guide/building.md).

```sh
git clone https://github.com/ccheever/laser && cd laser
python3 -B r/laser.py ask r/examples/ring.lsr
```

- **For proofs,** `check` and `stops` use the prover that comes with [Kani](https://model-checking.github.io/kani/): `cargo install kani-verifier`, then `cargo kani setup`.
- **For `fast` bodies,** build the checker once with [Lean](https://lean-lang.org): `cd r/blocks && lake build`. Without it the plain loops ship.
- **For colors in Vim and VS Code,** see [editors](editors/README.md).

Then read [the language in one page](r/README.md), or [how to change a program](r/guide/changing.md) if there is one already. Both are written for agents, as Laser is.

## How far it is

Laser is an experiment. It changes without notice, and nothing ships with it yet. These are measurements from December 2026:

- **Speed:** twelve plain programs took [0.89 to 0.93 of the time of Rust](llp/0068.007-plain-code-is-fast.rfc.md#part-2) on average. Laser had all its checks in, and Rust was built with `-O`, which doesn't check sums. The slowest of the twelve took 1.07.
- **Compiling:** a generated program of 55,000 lines took [5.7 s, and 0.6 s after a small change](llp/0068.006-cost-of-compiling.rfc.md). `rustc -O` took 56 s and 69 s for the same program as a single crate. For small programs there is no such gap, and Clang on plain C is as quick or quicker.
- **In use:** the runtime of a JavaScript engine is moving from C to Laser, [piece by piece](llp/0068.026-ibex-6s-pure-laser.rfc.md). What gets in its authors' way [decides what changes next](llp/0068.029-what-nobody-notices.research.md).

Two things are **not shown** yet: that a whole engine in Laser runs within 2 % of equally well-built C, which is the goal, and that agents need fewer tokens with it than with Rust. [The test for that](llp/0068-laser-s.rfc.md#the-test) is written down and hasn't been run.

**What "proved" rests on:** the prover, our compiler and Clang, and mistakes have been found and repaired in the parts that are ours. The checker for `fast` bodies is itself proved in Lean, but what reads the program for it is only tested. If a law isn't proved for every input, `check` says how far it got, for example "all cases up to 4 elements, and not found in 651,715 runs". [What you trust](llp/0068-laser-s.rfc.md#what-you-trust) has the whole list.

## What lies where

| | |
|---|---|
| `r/` | the compiler, its library, the [guides](r/README.md) and the tests |
| `one/` | programs and measurements that decisions rest on |
| `editors/` | colors for Vim and VS Code |
| `llp/` | why things are as they are, beginning with [LLP 0068](llp/0068-laser-s.rfc.md) and [how the language gets better](llp/0068.013-getting-better.rfc.md). [What an LLP is](https://github.com/ccheever/llp) |
| `issues/`, `rules/`, `scripts/` | open problems, how we work, and `npm run check` |

**Older names.** Until 29 December 2026 this language was called Laser S, and its files ended in `.lsrr`. Many documents still say so. Two earlier languages had the name Laser before it: they are at the tags `archive/k-2026-12-29` and `archive/v0-2026-12-11`, and older LLPs point at files that only exist there. The name stands for the beam of light and for the sailing dinghy.
