# Laser

A small systems language with one question: **can this `assert` fail?** You write the plain program with ordinary checks. Everything else, a law, a fact, a faster body, stands beside it
and can be taken away again without changing an answer.

```
fn push(edit r: Ring, x: u32) or Fault:
	if r.len == 4: return Fault.Full
	r.items[(r.from + r.len) % 4] = x
	r.len += 1

law a_full_ring_takes_no_more(edit r: Ring, x: u32):    // is given anything at all
	if r.from >= 4 or r.len > 4: return                 // there are no such rings
	let before = r
	if push(edit r, x) == Fault.Full: assert r == before
```

Everything that could go wrong is checked while the program runs: a result that does not fit, an index, a piece, a division, two names for one place. A check that fails stops the
program. Nothing but [holding](guide/holding.md) is refused for want of a proof, and no proof takes a check away.

To change a program, read [this short page](guide/changing.md). To write one, this one. The others:

| | |
| --- | --- |
| [Proofs](guide/proofs.md) | when `stops` lists what you know can't happen: `needs`, `gives`, `keep`, `each`, laws for all lengths |
| [Blocks](guide/blocks.md) | when one loop is too slow: many turns at once, or in instructions, if it is proved to be the same |
| [Machine](guide/machine.md) | vectors, single instructions, hashes, devices, what ships |
| [Calls and limits](guide/limits.md) | what a call reaches and a build may contain |
| [Threads](guide/threads.md) | `at once` and `tasks:` for several cores, with `build --cores`, `shared` for words that others change |
| [Holding](guide/holding.md) | beside a collector: who holds what |
| [JavaScript](guide/javascript.md) | a library for Node, Bun, browsers and Ibex |
| [Optimizers](guide/optimizers.md) | show that a pass changes nothing |
| [Building](guide/building.md) | C, other machines, what is kept, loops, clocks |

## Commands

`python3 -B laser.py …`

| | |
| --- | --- |
| `check FILE [LAW …]` | **all that is known** from runs and the prover, one line for each law and each function with something open |
| `ask FILE [LAW …]` | only the runs: look for an input that breaks a law, for `--seconds` each, and show the smallest. Each `pub` function has a law without writing one: `NAME_never_stops` |
| `ask … --old OLD` | also ask whether each function that changed still answers as it did in OLD |
| `stops FILE [FUNCTION …] [--in NAMES]` | every check that can fail for some input, with `--in cache` only in `cache.lsr`. `--within 10` tells what is known after 10 seconds, also with `check` |
| `doubt FILE … --in NAMES` | make small mistakes in these files, one at a time, and tell which ones no law notices |
| `run FILE` | run its `main` |
| `build FILE -o OUT` | a library (`.dylib`, `.so`) or plain C (`.c`), at `-O3` and with every check left in, and what others need to call its `pub` functions: a module for Rust (`.rs`), a header for C (`.h`) |
| `show FILE [NAME …]` | what became of each function and loop: instructions, vectors, and the checks that are left |
| `where FILE` | run its `main` and list the lines that take the time, and how many bytes each copies and asks for. Only on a Mac |
| `time FILE NAME LAW … --old OLD` | how long a call of `NAME` takes in these laws, against the one in OLD. Only on a Mac |

- An answer is *broken*, with the smallest input and what happened on the way, *always*, for every input there is, or *not found*, with how many runs it tried. That says nothing if the law doesn't look, so try `doubt`.
- Plain `for i in …` loops over arrays that call only small functions do many turns at a time, in vectors, with all their checks. So write the plain loop first, and look with `show` before you write a faster one.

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
- `match x:` takes a sum, a number or something that can fail. Its arms are
  `Int(n): …`, `Null, Missing: …`, `'a'..+26, '_': …` and `_: …`, and none may be left out.
- Words are `u8` to `u64` and `i8` to `i64`. A smaller one grows without being
  asked, and `u8(x)`, `u64(x)`, `i32(x)` make one of another size, with a check. `+% -% *% <<%` drop what does not fit, others check. In `u64(1) <<% n` the number needs its type. `>>` keeps the sign. Short
  forms: `x +%= 1`, `x <<%= 3`. Floats have a [part of their own](#floats).
- What binds more tightly comes first: `* / % *%`, then `+ - +% -%`, then `<< >> <<%`, `&`, `| ^`, then `== < <=` and the others, `not`, `and`, `or`. So `x & 7 == 0` means `(x & 7) == 0`. A sum beside a shift needs parentheses.
- `for x in xs:` goes through a list, a piece, an array or what a call gives, `for x in xs[1..<n]:` through a part of it, `for x, i in xs:` counts along, `for edit x in xs:` changes the elements where they lie, and `for i in 0..<n:` only counts.
  `for row, at in xs by 80:` goes through pieces of 80 elements, and `at` is the number of the first one in there. The last piece may be shorter.
  `x` is a name for the place, so nothing is copied.
- `let` is a value that stays, `var` one that changes. `var n = 0` is a `u32`, unless the number needs more, so write `var sum: u64 = 0`. `var i, j: u32` are two zeros.
- `Page()` is a record of zeros and empty lists. With anything in it, every field but a list has to be there.
- `x[a..<b]` and `x[a..+n]` are pieces. `read y = …` and `edit y = …` name a
  place. Everything else is a copy. A loan ends with the call or the block that it
  is for, so no record, sum, array or result can hold one.
- `try f()` passes a failure on, `fine(f())` asks for it, `match` takes it
  apart: its arms are `Fine(x): …` and `Failed(why): …`. A failure that nobody takes is refused.
- `with m.hold(x):` undoes what `hold` did on every way out of its block, also `try`. In `hold` stands `undone by drop(held)`, two more functions.
- To swap, `let was = xs[i]`, `xs[i] = xs[j]`, `xs[j] = was`. To fill a list, `xs.add_many(n, 0)`. To fill what is there, `clear(edit xs)` for zeros, or a loop.
- No list or piece has over 0x7fffffff elements. So `i + 1` fits if `i` was the number of one.
- **An `else:` takes the checks in its line**, behind `let`, `read p = …`, `edit p = …`, `xs[i] = …` or a call. With `let v = f(xs[i]) else: return`,
  an `i` that is too large returns. A check inside of `f` still stops.
  Lines may stand below it, if the last one leaves. To go on, `let v = xs[i] else: 0` or `v = f() else: 0`.
- `var x, y: T` start as zeros. `var x: T = unset` is for large arrays of words
  that are written before they are read. `ask` fills them with junk, and the
  prover with anything, so a law that depends on it breaks.
- A constant without a type, `const FRAMES = 512`, is a number that takes the type of what is next to it. With a fraction it is an `f64`, so beside an `f32` say `const HALF: f32 = 0.5`. With a type, `const MASK: u16 = 255`, it is that everywhere. `const SIZES: u16[] = [4, 8]` counts them.
- A local name hides a constant of the same name. A `note` may only look.
- `extern fn` is written in C, in the file of the same name with `.c`.
- `secret()` is a `u64` from the system that nobody can guess, to start a hash that strangers can't fill with collisions. In a law it is any number.
- `edit a, b: T` lends both, and `b, edit a: T` only `a`.
- A name is the file's own or of one that it uses. Another, like a storage core's `FRAMES`, is from the
  file that puts the program together. For that, [say](guide/building.md#names) `open FRAMES`.
- `Luck` is what a law and its models draw from: `any(edit luck, n)` is any
  number below n, and `odd(edit luck, n)` is nearly always 0.
- `wait` lets a function stop in the middle, and a law look there at its names and at
  where it is.
- A `pub fn` is what others call: C, Rust, Swift, JavaScript. It looks at what it is handed, and stops at nulls and overlaps. It gives a word or nothing back, and writes the rest into something that it was lent. [More](guide/building.md#c-and-rust)
- `inline fn` always becomes part of whoever calls it, and with a line `ships` at its start a function never does. `ships no check, no call, 12 a turn` also promises that no check is left, that
  it calls nothing, and that a turn takes at most 12 instructions, and `no memory` that nothing asks for any. `build` fails if that isn't so. [More](guide/machine.md#what-ships)
- `if guess(c):` stays a jump, so the processor guesses `c` and doesn't wait. That pays if it is nearly always right.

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

These are checks in every run of `ask`, `stops` lists them if they can fail, and `build` leaves them out. `each x in xs[0..<at]: x < key` says it of all elements, `old(xs)` is what an `edit` parameter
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
- **Small pieces of memory stay with the thread** when a list gives them back, at most some 260 KB, and the next list takes them. So many short lists need no arena.
- **A name for a place is over once its list may have moved, ended or been written over**, whether that happens here or in a function that you call, however deep.
  Then name the place again. Whoever is lent `edit nodes: Node[]` can't make the list longer, so names stay. Writing a word in place ends no name.
- **There are no lifetimes, and no function gives back a loan.** It gives back a number, and its caller goes there again. A tree is a list of nodes with numbers, because no type
  contains itself, also not through a list.
- An owner in a `match` is a name for the place, as in `One(tree): grow(edit tree)`, and no copy.
- If there is no memory left, the program stops. `xs.add(x) else: return Fault.Full` takes care of it. `ask` lets memory run out only where somebody waits for it so, and tells where it did.
  `stops` says once how many functions ask for memory. `copy` always stops then.
- Laws are given lists of any length. While they run, a list moves each time it grows, what it leaves behind is spoiled, and at the end nothing may be left over.
- A function that `wait`s can be lent a list and can't own one.

## One text for many types

```lsr
record Stack[T]:
	items: T[+]
	most: u32                                       // as many as there ever were
fn push(edit s: Stack[T], x: T):
	gives s.items.len > 0
	s.items.add(copy(x))
	s.most = max(s.most, s.items.len)
fn largest(xs: T[], key: fn(T) -> u32) -> u32:      // the number of the first one with the largest key
	needs xs.len > 0
	gives result < xs.len
	var best: u32 = 0
	for x, i in xs:
		if key(x) > key(xs[best]): best = i
	return best
fn length(word: u8[+]) -> u32: return word.len
law longest(a, b: u8[]):
	var words: Stack[u8[+]]
	words.push(a)                                   // the same as push(edit words, a)
	words.push(b)
	let i = largest(words.items, length)
	assert words.items[i].len == max(a.len, b.len) and words.most == 2
```

- **One capital letter in a type stands for any type.** A record lists its letters, and whoever uses it says which types they are: `Stack[u32]`. A function lists nothing. What its letters are follows from what it is given.
- Each type that is used gets a copy, and that is an ordinary function or record for `ask`, `check`, `stops`, `doubt`, `show`, C and JavaScript. `stops FILE push` is about all copies, and `stops FILE 'push[u32]'` about one.
- What a function does with its `x: T` has to work for the types that it is used with, and there is nothing to write about that. If it doesn't, the message has your line first, and then the line in the function and the types.
- In such a function, `copy(x)` and `take(edit x)` are right for every type: a word is just copied. Write `let y: T = copy(x)`, because without the `T` a copied `u32[4]` is a list. An `x: T` that is only read may be given a `u8[]` where `T` is `u8[+]`.
- `key: fn(T) -> u32` is given a function by its name. It is filled in like a type, so the call costs nothing. It can't bring values of its own along: if it needs some, write the loop.
- **`x.f(a)` is `f(x, a)`** for any function `f`, and `edit` goes without saying. The file where the record of `x` stands comes first.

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

| `use` | what is there |
| --- | --- |
| `map` | `Map[K, V]`: any key without floats, and a key `u8[+]` is asked for with any `u8[]`. `m.set(k, v)`, `m.get(k)` gives a copy or `Missing.NotThere`, `m.get_or(k, v)`, `m.has(k)`, `m.remove(k)`: was it there? `m.entries` is a list of `Entry[K, V]` with `key` and `value`, in the order in which keys came in. `m.find(k)` is a number in there, or `Missing.NotThere`, and `m.entry(k)` too, but makes a new one of zeros if there is none. `remove` keeps the order and moves all that is behind. `remove_unordered` puts the last one there, at once. Once `m.entries` is sorted, a map doesn't find its keys any more, so sort a copy |
| `sort` | `sort(edit xs)` for numbers and texts, `sort_by(edit xs, key)`, `sort_with(edit xs, before)`. What is equal keeps its order. `search(xs, x)`: the first place in a sorted list that is not less. `reverse(edit xs)` |
| `text` | `out.add_number(n)` for every kind of number, a float with the fewest digits that read back as it, `out.add_fixed(x, 2)` with the nearest two digits, and of two that are as near the even one, `out.add_hex(n, 8)`, `out.add_char(c)` in UTF-8. `to_u64(text)` takes only digits, `to_i64` and `to_f64` also a sign, and all give a number, or `NotANumber.NoNumber` or `.TooLarge`. `index_of(text, what)` or `Absent.NotFound`, `starts_with`, `ends_with`, `split(text, by)` gives `Part`s, and `trim(text)` one: `text[p.from..<p.to]`. `out.said(a, b, c)` adds three texts, `join(texts, by)`, `is_space(c)`, `is_utf8(text)`, `char_size(text)` |
| `pool` | `Pool[T]`: `let id = p.insert(x)`, `p.at(id)` gives its number in `p.places`, or `Stale.Gone`: `p.places[i].value`. `p.get(id)` gives a copy, `p.has(id)`, `p.remove(id)` gives it back. `p.count` is how many there are. An `Id` that is out of date is noticed, also in another pool or a copy |
| `heap` | `Heap[K, V]`: `h.push(k, v)`, `h.pop()` gives the `Item` with the smallest `key`, or `Empty.Nothing`. Before that it is `h.items[0]`, if `h.items.len > 0` |
| `bits` | `Bits`: `b.set(n)`, `b.unset(n)`, `b.has(n)`, `b.count()`, `b.next(from)` or 0xffffffff, `b.join(other)`, `b.keep_common(other)` |
| `floats` | `copysign(x, sign)`, `bits16_of(x)`, a float of 16 bits, rounded once |

- A law is given only maps, pools and heaps that are in order. For a record of your own, where `each` can't say all that has to hold, write `fn tidy(edit r: R)` beside it: it puts right what a law is given.
- What a map, a sort and a pool ask of any type is there for your own functions too: `hash(x, seed)`, `<` between texts, `rank(x)`, which is a `u64` in the order of `x`, and `unique()`, a number that nothing else gets.

## Floats

`f64` and `f32`. What you write is what is done: each operation is rounded by itself, to the nearest, on every machine.

```
fn mean(xs: f64[]) -> f64:
	var sum: f64 = 0
	for x in xs: sum += x
	return sum / f64(xs.len) if xs.len > 0 else 0
law of_two(a, b: f64):
	let xs: f64[2] = [a, b]
	assert alike(mean(xs), (0 + a + b) / 2)
```

- Nothing stops: `1 / x` may be `inf`, and `inf - inf` is `nan`. Those two are names, unless you use the names yourself. If they must not be there, ask `is_finite(x)` or `is_nan(x)`.
- `nan == nan` is false and `0 == -0` is true, as everywhere. **`alike(a, b)`** asks whether two values are the same: NaN is like NaN, and 0 is not like -0. A law nearly always wants that.
- `floor`, `ceil`, `trunc`, `nearest` (halves to the even side), `sqrt`, `abs` (also for `i8` to `i64`), `min` and `max` (NaN if one is NaN), `min_number` and `max_number` (the other one then), and
  `fused(a, b, c)`, which is `a * b + c` and rounds once. Nobody fuses for you.
- **A float and a word never mix by themselves.** `f64(n)` stops if no float is equal to `n`, and `rounded(n)` takes the nearest one. `u32(x)` stops for a fraction, so say which way it goes:
  `u32(floor(x))`. `whole(x)` cuts to an `i64` and never stops: NaN is 0. `f32(x)` rounds an `f64`.
- `bits(x)` is the word with the same bits, and `of_bits(w)` the way back. There is one NaN: `bits` never gives another.
