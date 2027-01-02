# Changing a program

For whoever has a program in S before them and wants to change it. This page is enough for most changes, and `grep -rn WORD guide std` finds the rest. [The first page](../README.md) has the whole language.

## Read it

```lsr
use text                                                // names of another file, or of the library in r/std
const MOST = 512
sum Fault: Missing = 1, Full                            // plain names, or cases with parts: Int(n: i64)
record Item: size, kind: u32
record Shelf:
	most: u32
	items: Item[+]                                      // a list that owns its elements and can grow
	each i in items: i.size <= most                     // holds for every element, whenever somebody reads one

fn put(edit s: Shelf, item: Item) -> u32 or Fault:      // changes `s`, reads `item`. Gives a number, or why there is none
	needs item.size <= s.most                           // whoever calls it makes sure of this
	gives result < s.items.len                          // and may count on this
	if s.items.len == MOST: return Fault.Full
	s.items.add(item) else: return Fault.Full           // the `else:` takes every check in its line that fails
	return s.items.len - 1
law what_is_put_is_there(edit s: Shelf, item: Item):    // is run with values of every kind, and proved if possible
	if item.size > s.most: return
	let at = s.put(item) else: return                   // `s.put(item)` is `put(edit s, item)`
	assert s.items[at] == item
```

| | |
| --- | --- |
| `u32[]`, `u32[4]`, `u32[+]` | a loan of any length, an array, a list that owns and grows. Each works where a `u32[]` is wanted |
| `xs[a..<b]`, `xs[a..+n]` | a piece from `a` up to before `b`, or `n` from `a` on |
| `let`, `var` | a value that stays, one that changes. Both are copies |
| `read p = s.items[i]`, `edit p = …` | a name for the place itself, until its list may move or end |
| `+ - * << u8(x)` | stop the program if the result doesn't fit. `+% -% *% <<%` drop what doesn't |
| `try f()` | hands a failure on to whoever called this. A check in the same line isn't one: `try f(xs[i])` stops at a wrong `i`, where an `else:` would take it |
| `let x = f() else: 0`, `… else: return` | another value, or a way out |
| `x: T` | any type. Each type that is used gets a copy of the function |

**A tab begins a block, and one line may follow its `:`.** An operator stands at the end of a line that goes on. `x & 7 == 0` means `(x & 7) == 0`, unlike in C.

## Run it

`python3 -B laser.py …`, in this order:

| | |
| --- | --- |
| `check FILE` | first and last. Runs the laws and asks the prover. One line for each law, and for each function with something open |
| `check FILE put what_is_put_is_there` | the same for these, and much faster |
| `ask FILE LAW --seconds 10` | only the runs, with the smallest input that breaks the law. `note "at", at` in the law or the function shows a value |
| `stops FILE [FUNCTION]` | every check that some input can fail. With `--inputs` also such an input, if runs find one |
| `build FILE -o OUT.c`, `… -o OUT.dylib` | what ships. It refuses what is wrong, and no check is taken out for want of a proof |
| `ask FILE --old OLD.lsr` | does each function that changed still answer as in the copy from before? The best question after a change that should change nothing |
| `show FILE [FUNCTION]` | instructions, vectors and checks that are left, for each loop. `--ran 'COMMAND {}'` runs a command with the library in the place of `{}` and counts them |
| `time FILE FUNCTION LAW --old OLD.lsr` | is it faster now? Only on a Mac |

`stops` looks at each function by itself, with everything that its callers could hand it. So a line in there isn't a mistake yet. It asks for one of these:

- **It can happen.** `else:` in that line, or an `if` before it.
- **It can't, and callers know why.** `needs i < xs.len` at the start of the function. Then `stops` asks each caller, who may need the same line, up to the one who knows it.
- **It can't, and a loop knows why.** `keep at <= xs.len` as the first line of the loop.
- **It can't, and the record knows why.** `each i in items: …` in the record.
- **`may go on for ever`** is right if a step can be 0, as in `at +%= step`. `stops` wants to see one number that goes up in every turn, or down. If a loop ends for another reason, the line stays there and is no mistake. To have it shown, count the turns: a search in a table goes `for _ in 0..<slots.len:`, with the way out inside, and one along a chain `while at < next.len and many < next.len:`, with `many += 1` in it.
- **`no answer in time`** says nothing about the program. Try `--seconds 60`.

**Don't write an `else:` only to please `stops`.** If you are sure that an index is right, `needs` or `assert` say so, and a run tells you when you were wrong. An `else: return` hides it.
If what ships shall go on all the same, say both: `needs i < xs.len`, and `else: return Fault.Failed` behind `xs[i]`. Then a law stops at the first one, `stops` lists who calls it wrongly, and what ships gives the failure.

## What a change brings with it

| New | What else |
| --- | --- |
| anything | [a law that says what it is for](#a-law-for-your-change) |
| a field | each `Item(a:, b:)` has to give it, but for a list, which begins empty. `Item()` is all zeros. If the record lies in a file or C reads it, its place counts, and gaps have to be named: `_: u8[4]` |
| a parameter | each call, the laws, and C if it is a `pub fn`. `build -o OUT.h` writes the new header |
| a case of a sum | each `match` that has no `_:`. The compiler lists them all, so leave the `_:` out where you want to hear of new cases |
| a way to fail | `or Fault` behind the result, and each caller says `try` or `else:`, or it doesn't build |
| a function | a law for it. Take a slow and plain version of the same, and `assert` that both agree. Give it only what the function reads: with a whole heap as input there are 50 runs in a second and not a million |
| a file | `use name` in each file that needs it. A name is the file's own or of one that it uses itself. Two files may have the same name, `use iter as i` tells them apart: `i_leave` |
| `extern fn` | the C in the file of the same name with `.c`. Beside a collector also [`quiet` or `holds x`](holding.md) |

No function can be called `size`, nor like one of the language that takes the same things: `min`, `max`, `abs`, `hash`, `rank`, `copy`, `take`, `old`, `guess`, `ones`, `high`, `floor` and so on. The compiler
says so where you declare it. As parameters and variables all of these names are free.

## A law for your change

**Let each change come with a law that says what it is for, so that `check` notices if somebody else's change breaks it later.** Nobody else knows it as well as you do now. Twenty agents made ten changes, each alone. Those who were told this sentence wrote laws that stopped seven of seven wrong merges, and the laws of the others stopped two of six.

- **Say what the change is for, not how it works inside.** "A halted market gives no line `trade`" is a good one. "These ids aren't sorted" notices no mistake and breaks at the next good idea.
- **Draw commands from the table by which the program reads them,** if it has one, and not from a list in the law. Then the law also tries commands that are added later.
- **Try it.** Break what your change does, in a way that somebody could who doesn't know of it. Does the law notice?

## What it says, and what to do

| | |
| --- | --- |
| `first is over: what it leads to may have moved or ended at line 3` | something was added to the list. Do that first, or name the place again after it |
| `… looks at s.items, and put, further on in this call, changes them` | work the second one out in a line of its own before |
| `two names for one place, and one may change it` | `stops` sees that `m[a..<b]` and `m[b..<c]` lie apart if it knows `a <= b <= c`. Else `let ok = merge(…) else: return` |
| `this has a list, and two cannot own it` | `copy(x)`, or `take(edit x)`, which leaves an empty one. In a `for` or `match` the name is only another word for the place |
| `the result does not fit`, `the number does not fit` | a larger type, as in `u64(a) * b`, or `+%` if it may go round, or an `else:` in its line. A fact is worked out with checks too, so `result - from == n` also needs `result >= from` in front. `f64(n)` stops if no float is equal to `n`, and `rounded(n)` takes the nearest one |
| `there is no such element` | the number is too large. If that can't happen, `needs i < xs.len`, else an `else:` in the line |
| `wanted u32, found u64` | `u32(x)`, which stops if it doesn't fit, or `u32(x) else: …` in a line with `let` |
| `here nobody looks at that and all goes on` | `return fail(…)`. A door for C, which can't fail, says `let _ = fail(…)` and leaves in the next line, with a constant or with what it was handed |
| `wanted u32, found u32 or Fault` | `try f()`, or `let x = f() else: …` |
| `there is no such piece`, in `stops` | say how long: `needs items.len <= places.len`, in each function on the way |
| `nobody held it in line 8` | [Holding](holding.md) |

## Speed

- **Write the plain loop first.** `for x in xs:` with ordinary checks becomes vectors by itself, and `show` says for each loop whether it did and why not.
- **Keep sums, maxima and the like.** A loop that keeps something else from turn to turn, as in `if x == k: last = i + 1`, does one turn after the other, as Clang makes mistakes with some of those. `last = max(last, i + 1 if x == k else 0)` keeps the same and is about twice as fast.
- **`inline fn walk(xs: u32[], back: bool)`** that is called with `true` in one place and with `false` in another becomes two loops, and neither asks for `back` any more.
- **Vectors** are types like `f32x4`. A record or a list keeps their words: `base: f32[4]`, `g.base[0..+4] = v` and `f32x4(g.base[0..+4])`. `min` and `max` take them, `x += y` works, and `d.narrow()` makes the nearest smaller floats.
  A function gives two of them back through `edit a, edit b: f32x4`, or as a record of words. `inline`, both cost nothing. [More](machine.md)
- **Put what is large last in a record.** Small fields behind a large array take more instructions, each time that somebody uses them. `show` says where.
- What is rare goes into a function of its own, in an arm that returns what it gives. Else the common way saves registers for it.

## Memory

- If there is no memory left, `xs.add(x)` stops the program, or takes the `else:` in its line. `ask` lets memory run out only where somebody waits for it so, and tells where it did.
  `stops` says once how many functions ask for memory. `copy` always stops then, so it can't stand in a line with an `else:`.
- A list that is full moves to twice its room, or to what is asked for if that is more, and to at least 4 elements. While it moves, both are there. `xs.room(n)` before the first `add` asks once.
- Up to 4,096 bytes it asks for the next power of two, above that for just as much as it needs.
- Small pieces of memory stay with the thread when a list gives them back, and the next list takes them: up to 32 pieces of each size up to 4,096 bytes, some 260 KB in all. So many short lists need no arena, and under a tight limit a list that grew in steps has left its smaller pieces there.
- `var x: T = unset` is for large arrays of words that are written before they are read. `ask` fills them with junk, and the prover with anything, so a law that depends on it breaks.
- No list, piece or thing that C hands over has more than 0x7fffffff elements, or more than 4,000,000,000 bytes if an element is smaller than a megabyte. A `pub fn` stops at more. An array in a record [may be longer](machine.md#a-heap-in-bytes-where-nothing-needs-a-check).
