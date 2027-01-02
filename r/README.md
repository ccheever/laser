# Laser

A small systems language with one question: **can this `assert` fail?** You write the plain program with ordinary checks. Everything else, a law, a fact, a faster body, stands beside it
and can be taken away again without changing an answer.

**This page is all that you have to read before a first program.** The [rest of the guide](#the-rest-of-the-guide) has a page for each subject, and `grep -rn WORD r/guide r/std` finds the line for a word, also for
one [from elsewhere](guide/elsewhere.md) like `HashMap`, `malloc` or `size_t`.
To change a program that is there, read [this short page](guide/changing.md) and not this one.

## A whole program

```lsr
sum Fault: Full, Empty
record Ring:                                            // at most four numbers, and the oldest leaves first
	items: u32[4]
	from, len: u32
fn sound(r: Ring) -> bool: return r.from < 4 and r.len <= 4
fn push(edit r: Ring, x: u32) or Fault:                 // may change `r`, and gives nothing back, or a Fault
	needs sound(r)                                      // whoever calls it makes sure of this
	gives sound(r)                                      // and may count on this
	if r.len == 4: return Fault.Full
	r.items[(r.from + r.len) % 4] = x
	r.len += 1
fn pop(edit r: Ring) -> u32 or Fault:
	needs sound(r)
	gives sound(r)
	if r.len == 0: return Fault.Empty
	let x = r.items[r.from]
	r.from = (r.from + 1) % 4
	r.len -= 1
	return x

law a_full_ring_takes_no_more(edit r: Ring, x: u32):    // is given anything at all
	if not sound(r): return                             // there are no such rings
	let before = r
	if push(edit r, x) == Fault.Full: assert r == before

sum Command: Push(x: u32), Pop
law like_a_list(commands: Command[]):                   // any commands, and any number of them
	var r: Ring
	var model: u32[+]                                   // does the same, and is too simple to be wrong
	for c in commands:
		match c:
			Push(x):
				if model.len == 4: assert push(edit r, x) == Fault.Full
				else:
					assert fine(push(edit r, x))
					model.add(x)
			Pop:
				if model.len == 0: assert pop(edit r) == Fault.Empty
				else: assert pop(edit r) == model.remove(0)
```

Everything that could go wrong is checked while the program runs: a result that does not fit, an index, a piece, a division, two names for one place. A check that fails stops the
program. Nothing but [holding](guide/holding.md) is refused for want of a proof, and no proof takes a check away.

**Write a law like `like_a_list` for every program.** Each command is done to the program and to a model, a list that is searched from its beginning or whatever else is slow and simple, and all answers are
compared. So nobody has to think of the cases, and no generator or harness has to be built beside it. With `r.items[r.len] = x` in `push`, `check` says:

```text
like_a_list: the assert is false, ring.lsr:39 (3 runs, 0.000 s)
  commands = [Command.Push(0), Command.Pop, Command.Push(1), Command.Pop]
  left:  Fine(0)
  right: 1
```

If the same key has to come again, say `x % 8` in the law, so that few are drawn.

## From the first build to a fast and shown program

1. **Write all of it plainly**, with such a law beside it.
2. **`build FILE -o OUT.c`** until nothing is refused. It lists many mistakes at once, so mend them all before you ask again.
3. **`check FILE`**, and mend what is broken. What is only *open* can wait.
4. **`doubt FILE --in NAME`** makes small mistakes in the program and lists those that no law notices. Each asks for one more command, or one more `assert`.
5. **Fast.** Give it a `fn main():` that makes a large input and works on it. `where FILE` runs that and lists the lines that take the time. `show FILE NAME` says which checks are left in a loop, and if it has vectors. Change one thing. Then `ask FILE --old OLD.lsr` says
   if each function still answers as before, and `time FILE NAME LAW --old OLD.lsr` if it is faster.
6. **Shown.** `stops FILE` lists every check that some input can fail. If that can happen, put an `else:` in its line or an `if` before it. If it can't, [say why](#what-has-to-hold). `--inputs` shows what breaks them. It is done when all functions *fail no check*.

## Commands

`python3 -B laser.py …`

| | |
| --- | --- |
| `check FILE [LAW …]` | **all that is known** from runs and the prover, one line for each law and each function with something open |
| `ask FILE [LAW …]` | only the runs: look for an input that breaks a law, for `--seconds` each, and show the smallest. Each `pub` function has a law without writing one: `NAME_never_stops` |
| `ask … --old OLD` | also ask whether each function that changed still answers as it did in OLD |
| `stops FILE [FUNCTION …] [--in NAMES]` | every check that can fail for some input, with `--in cache` only in `cache.lsr`. `--within 10` tells what is known after 10 seconds, also with `check` |
| `stops FILE --inputs` | the same, with what each function was given when a check failed, and whether C can bring that about |
| `doubt FILE … --in NAMES` | make small mistakes in these files, one at a time, and tell which ones no law notices |
| `run FILE` | run its `main` |
| `build FILE -o OUT` | a library (`.dylib`, `.so`) or plain C (`.c`), at `-O3` and with every check left in, and what others need to call its `pub` functions: a module for Rust (`.rs`), a header for C (`.h`) |
| `show FILE [NAME …]` | what became of each function and loop: instructions, vectors, and the checks that are left |
| `where FILE` | run its `main` and list the lines that take the time, and how many bytes each copies and asks for. Only on a Mac |
| `time FILE NAME LAW … --old OLD` | how long a call of `NAME` takes in these laws, against the one in OLD. Only on a Mac |

- An answer is *broken*, with the smallest input and what happened on the way, *always*, for every input there is, or *not found*, with how many runs it tried. That says nothing if the law doesn't look, so try `doubt`.
- Plain `for i in …` loops over arrays that call only small functions do many turns at a time, in vectors, with all their checks, if all that they keep from turn to turn is sums, maxima and the like. So the place of the last hit is `last = max(last, i + 1 if xs[i] == k else 0)`. Write the plain loop first, and look with `show` before you write a faster one.

## Elsewhere you write, here you write

What is refused most often. [Words from elsewhere](guide/elsewhere.md) has more.

| Elsewhere | Here |
| --- | --- |
| `&&`, `\|\|`, `!x` | `and`, `or`, `not x` |
| `elif x:`, `else if (x) {` | `else if x:` |
| `if a: y = 1 else: y = 2` | `y = 1 if a else 2`, or two lines |
| `struct P`, `class P`, `enum K` | `record P:`, `sum K: A, B` |
| `i++` | `i += 1` |
| `0..n`, `range(n)`, `xs[1..]` | `0..<n`, `xs[1..<xs.len]` |
| `reversed(xs)`, `(0..n).rev()` | `for i in 0..<n:`, and in it `xs[n - 1 - i]` |
| `loop:`, `while let x = xs.pop():` | `while true:`, `while xs.len > 0:` |
| `len(xs)`, `xs.len()`, `x.min(y)` | `xs.len`, `min(x, y)` |
| `xs.push(x)`, `xs.append(x)` | `xs.add(x)` |
| `x as u32`, `(uint32_t)x` | `u32(x)`, which checks that it fits. `d as i16` are the same 16 bits as another word |
| `c == "a"`, `let s = "abc"` | `c == 'a'`, `read s = "abc"` |
| `/* … */`, `# …` | `// …` |
| `a; b`, `{ … }`, four spaces | a line for each, and one tab further in after a `:` |
| `const N = 4` in a function | the same at the top of the file |
| `assert x > 0, "too small"` | `note "too small", x` in the line before |
| `Wrong(why: x)` for a new value | `Command.Wrong(why: x)` |
| `return match k:` | `return` in each arm |
| `return (a, b)`, `let (a, b) = f()` | a record: `return Found(at:, value:)` |
| `print(x)` | `note "x", x` |

## The language in one page

```
use model                                           // its names are now names here
const FRAMES = 512
sum Fault: Missing = 4096, Full                     // or cases with parts: sum Value: Null, Int(n: i64)
record Page:                                        // no hidden gaps, so a file can hold it
	body: u64[496]
	sum: u64
	_: u64[15]

fn find(p: Page, x: u64) -> u32 or Fault:           // a value, or why there is none
	for i in 0..<p.body.len:
		if p.body[i] == x: return i
	return Fault.Missing
fn wipe(edit words: u64[], from: u32):              // a loan of any length. `edit` says that it changes
	clear(edit words[from..<words.len])
law wiped(edit p: Page, luck: u32):
	if luck > 496: return
	wipe(edit p.body, from: luck)                   // names are optional, but a wrong one is refused
	let at = find(p, 0) else: return                // what to do if anything in it fails
	assert at <= luck
	read bytes = p as u8[4096]                      // the same bytes, seen as something else
	note "found", at                                // shown when the law breaks
```

A block stands one **tab** further in after a `:`, and `a if c else b` is a value.

- One statement may follow its `:`. `pass` does nothing.
- A line goes on inside brackets, and after a comma or an operator. Any other line that
  stands further in without a `:` above it is refused, and so are spaces.
- `Page(sum: 1, body:)` makes a record, and `body:` is short for `body: body`.
- `Page()` is a record of zeros and empty lists. With anything in it, every field but a list has to be there.
- `match x:` takes a sum, a number or something that can fail. Its arms are
  `Int(n): …`, `Null, Missing: …`, `'a'..+26, '_': …` and `_: …`, and none may be left out.
- Words are `u8` to `u64` and `i8` to `i64`. A smaller one grows without being
  asked, and `u8(x)`, `u64(x)`, `i32(x)` make one of another size, with a check. `+% -% *% <<%` drop what does not fit, others check. In `u64(1) <<% n` the number needs its type. `>>` keeps the sign. Short
  forms: `x +%= 1`, `x <<%= 3`. Floats have a [part of their own](#floats).
- **The order of operators.** What binds more tightly comes first: `* / % *%`, then `+ - +% -%`, then `<< >> <<%`, `&`, `| ^`, then `== < <=` and the others, `not`, `and`, `or`. So `x & 7 == 0` means `(x & 7) == 0`. A sum beside a shift needs parentheses. In `n += f(edit n)`, `xs[n] = f(edit n)` and `rows[n].add(f(edit n))` the value is done first, and then the place.
- `for x in xs:` goes through a list, a piece, an array or what a call gives, `for x in xs[1..<n]:` through a part of it, `for x, i in xs:` counts along, `for edit x in xs:` changes the elements where they lie, and `for i in 0..<n:` only counts.
  `x` is a name for the place, so nothing is copied, and it sees what the turn does to that place in another way.
- `let` is a value that stays, `var` one that changes. `var n = 0` is a `u32`, unless the number needs more, so write `var sum: u64 = 0`. `var x, y: T` start as zeros.
- `x[a..<b]` and `x[a..+n]` are pieces. `read y = …` and `edit y = …` name a
  place. Everything else is a copy. A loan ends with the call or the block that it
  is for, so no record, sum, array or result can hold one.
- `edit a, b: T` lends both, and `b, edit a: T` only `a`.
- `try f()` passes a failure on, `fine(f())` asks for it, `match` takes it
  apart: its arms are `Fine(x): …` and `Failed(why): …`. A failure that nobody takes is refused.
- **An `else:` takes the checks in its line**, behind `let`, `read p = …`, `edit p = …`, `xs[i] = …` or a call. With `let v = f(xs[i]) else: return`,
  an `i` that is too large returns. A check inside of `f` still stops.
  Lines may stand below it, if the last one leaves, or it gives another value in place of the failure. To go on, `let v = xs[i] else: 0` or `v = f() else: 0`.
- To swap, `let was = xs[i]`, `xs[i] = xs[j]`, `xs[j] = was`. To fill a list, `xs.add_many(n, 0)`. To fill what is there, `clear(edit xs)` for zeros, or a loop.
- No list or piece has over 0x7fffffff elements, or over 4,000,000,000 bytes if an element is smaller than a megabyte. So `i + 1` fits if `i` was the number of one.
- A constant without a type, `const FRAMES = 512`, is a number that takes the type of what is next to it, like `5` in `x +% 5` or in `(x if c else 5) * y`. With a fraction it is an `f64`, so beside an `f32` say `const HALF: f32 = 0.5`. With a type, `const MASK: u16 = 255`, it is that everywhere. `const SIZES: u16[] = [4, 8]` counts them.
- A name is the file's own or of one that it uses. A local name hides a constant of the same name.
- A `pub fn` is what others call: C, Rust, Swift, JavaScript. It looks at what it is handed, and stops at nulls and overlaps. It gives a word or nothing back, and writes the rest into something that it was lent. [More](guide/building.md#c-and-rust)
- `extern fn` is written in C, in the file of the same name with `.c`.

## What has to hold

`stops` looks at each function by itself, and most of what it needs it finds out alone. If it lists a check that you know can't fail, say why:

```
fn place_of(keys: u64[], key: u64) -> u32:
	needs keys.len <= 512                           // whoever calls it makes sure of this
	gives result <= keys.len                        // and may count on this
	var at: u32 = 0
	while at < keys.len and keys[at] < key:
		keep at <= keys.len                         // so before every turn, and after the last one
		at += 1
	return at
```

These are checks in every run of `ask`, `stops` lists them if they can fail, and `build` leaves them out. It also lists loops that may never end. A search in a table is shown to end if it counts its turns, `for _ in 0..<slots.len:` with a `return` inside, and one along a chain with `and many < next.len` in its `while`. `each x in xs[0..<at]: x < key` says it of all elements, `old(xs)` is what an `edit` parameter
was at the start, and `fails …` is what holds if the function fails. A record says what holds for its lists in the same way, `each n in nodes: n.next < nodes.len`, and then whoever reads a node may count on it.
[Proofs](guide/proofs.md) has the rest.

## Lists that grow

`T[+]` is a list that owns its elements. It starts empty, lies in one piece, and works wherever a `T[]` does. Text is a `u8[+]`.

```
const NONE = 0xffffffff
record Node:
	first, next: u32                                // numbers of other nodes, or NONE
	from, to: u32
record Tree:
	text: u8[+]
	nodes: Node[+]

fn node(edit t: Tree, word: u8[]) -> u32:           // `edit t: Tree` says that the lists in it may grow, move or end
	gives result < t.nodes.len                      // so whoever calls it can look there, and `stops` knows it
	let from = t.text.len
	t.text.add_all(word)
	t.nodes.add(Node(first: NONE, next: NONE, from:, to: t.text.len))
	return t.nodes.len - 1
fn child(edit t: Tree, of: u32, word: u8[]) -> u32:
	needs of < t.nodes.len
	let new = node(edit t, word)                    // first what may move the list, then the names for places in it
	edit parent = t.nodes[of]
	t.nodes[new].next = parent.first
	parent.first = new
	return new
fn letters(word: u8[]) -> Tree:
	var t = Tree()                                  // a list that is left out is empty
	for i in 0..<word.len: node(edit t, word[i..+1])
	return t                                        // what is not handed over ends here
law children_come_first(edit t: Tree, word: u8[]):
	if t.nodes.len == 0: return
	let new = child(edit t, 0, word)
	assert t.nodes[0].first == new
	read n = t.nodes[new]
	assert t.text[n.from..<n.to] == word
```

- `xs.add(x)`, `xs.add_all(some)`, `xs.add_many(n, x)`, `xs.pop()`, `xs.remove(i)` gives element `i` and moves up those behind it, `xs.cut(n)` keeps the first `n`, `xs.room(n)` asks for room for `n` more. `[]` is an
  empty list, and `[a, b]` one with two. `xs.add_all(xs[a..<b])` repeats a part of the list itself.
- **One owner.** What has a list in it has one owner, and `let b = a` is refused. `copy(a)` makes another one. `take(edit a)`
  hands it over and leaves an empty one, so nothing is ever in a state of having been moved away. A function that gives back one of its own just says `return a`.
- **It ends with its name**, with the owner around it, or when something else takes its place. Nobody writes that.
- **A name for a place is over once its list may have moved, ended or been written over**, whether that happens here or in a function that you call, however deep.
  Then name the place again. Whoever is lent `edit nodes: Node[]` can't make the list longer, so names stay. Writing a word in place ends no name.
- **There are no lifetimes, and no function gives back a loan.** It gives back a number, and its caller goes there again. A tree is a list of nodes with numbers, because no type
  contains itself, also not through a list.
- An owner in a `match` is a name for the place, as in `One(tree): grow(edit tree)`, and no copy.
- If there is no memory left, the program stops. `xs.add(x) else: return Fault.Full` takes care of it. No `else:` does that for a `copy`.

## One text for many types

**One capital letter in a type stands for any type:** `record Stack[T]: items: T[+]`, `fn largest(xs: T[], key: fn(T) -> u32) -> u32`. Whoever uses the record says which type, `Stack[u32]`, and a function finds it out. `key` is given a function by its name.
**`x.f(a)` is `f(x, a)`** for any function `f`, and `edit` goes without saying. The file where the record of `x` stands comes first. [More](guide/types.md#one-text-for-many-types)

## Floats

`f64` and `f32`. What you write is what is done: each operation is rounded by itself, to the nearest, on every machine. Nothing stops: `1 / x` may be `inf`, and `inf - inf` is `nan`.
**A float and a word never mix by themselves.** `f64(n)` stops if no float is equal to `n`, and `rounded(n)` takes the nearest one. `u32(x)` stops for a fraction, so say which way it goes: `u32(floor(x))`.
A law compares with `alike(a, b)`, where NaN is like NaN. [More](guide/types.md#floats)

## The library

`use map` takes `map.lsr` beside your file, or the one in `r/std` if there is none. If one of yours could mean the same, S says so.

```lsr
use map
use sort
use text
fn least_used(a, b: Entry[u8[+], u32]) -> bool: return a.value < b.value
fn report(text: u8[]) -> u8[+]:                     // each word and how often it is there, the rarest first
	var many: Map[u8[+], u32]
	for p in split(text, " "):
		if p.from < p.to: many.entries[many.entry(text[p.from..<p.to])].value += 1
	sort_with(edit many.entries, least_used)
	var out: u8[+]
	for e in many.entries:
		out.add_all(e.key)
		out.add(' ')
		out.add_number(e.value)
		out.add('\n')
	return out
law counted(): assert report("a b  a") == "b 1\na 2\n"
```

| `use` | the most used of [what is there](guide/library.md) |
| --- | --- |
| `map` | `Map[K, V]`: `m.set(k, v)`, `m.get(k)` or `Missing.NotThere`, `m.get_or(k, v)`, `m.has(k)`, `m.remove(k)`, `m.entries` with `key` and `value` in the order in which keys came in, and `m.entry(k)`, the number of one in there, made of zeros if there was none |
| `sort` | `sort(edit xs)`, `sort_by(edit xs, key)`, `sort_with(edit xs, before)`, `search(xs, x)` in a sorted list, `reverse(edit xs)` |
| `text` | `out.add_number(n)`, `out.add_fixed(x, 2)`, `to_u64(text)`, `to_f64(text)`, `index_of(text, what)`, `starts_with`, `split(text, by)`, `trim(text)`, `join(texts, by)` |
| `heap` | `Heap[K, V]`: `h.push(k, v)`, and `h.pop()` gives the `Item` with the smallest `key`, or `Empty.Nothing` |
| `pool` | `Pool[T]`: `p.insert(x)` gives an `Id` for as long as `x` is there, `p.get(id)`, `p.at(id)`, `p.remove(id)` |
| `bits`, `floats`, `line` | sets of numbers, `copysign` and floats of 16 bits, messages between tasks |

## The rest of the guide

None of it is needed for a first program.

| | |
| --- | --- |
| [Proofs](guide/proofs.md) | when `stops` lists what you know can't happen: `needs`, `gives`, `keep`, `each`, laws for all lengths |
| [Library](guide/library.md), [types](guide/types.md) | all functions of the library, any type, floats |
| [Blocks](guide/blocks.md) | when one loop is too slow: many turns at once, or in instructions, if it is proved to be the same |
| [Machine](guide/machine.md) | vectors like `u8x16`, single instructions, `inline` and `ships`, hashes, devices |
| [Calls and limits](guide/limits.md) | what a call reaches and a build may contain |
| [Threads](guide/threads.md) | `at once` and `tasks:` for several cores, with `build --cores`, `shared` for words that others change |
| [Holding](guide/holding.md) | beside a collector: who holds what |
| [JavaScript](guide/javascript.md) | a library for Node, Bun, browsers and Ibex |
| [Optimizers](guide/optimizers.md) | show that a pass changes nothing |
| [Building](guide/building.md) | C, other machines, what is kept, loops, clocks |
