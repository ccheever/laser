# Holding

For programs beside a collector: an object is a number, `u32` or `u64`, and a call that may collect takes away every object that nobody holds. S looks at that as soon as one function of the
program says `holds`, in each `build`, `run`, `check` and `stops`. Whoever uses a number after such a call that could be an object, and that nobody held during it, doesn't build:

```
heap.lsr:9: `t` is given to part as r, and nobody held it in line 8, where run may collect. Hold it before that, `with m.hold(t):`, or say who does, `t held by …`. If it is a number, …
heap.lsr:21: nobody holds `u` here: fill needs t while it runs, and may collect
```

The first line of a file says what can be done, and those that follow only what is wrong.

## What to say once

```
fn held(m: Cage) -> u64: return m.sp
fn drop(edit m: Cage, was: u64): m.sp = was
fn hold(edit m: Cage, x: u64):
	undone by drop(held)                                // so there is `with m.hold(x):`
	holds x                                             // and `x` stays until then
	…
extern fn c_call(edit m: Cage, f, self: u64) -> u64: holds f, self      // it may collect, and holds these itself
extern fn c_send(edit m: Cage, x: u64) -> u64: takes x                  // it holds `x` only until it has used it. Whoever wants `x` afterwards has to hold it. Also `holds f, takes x`
extern fn c_floor(x: f64) -> f64: quiet                                 // it never collects
extern fn c_get(edit m: Cage, x: u64) -> u64                            // it may collect, and holds nothing
```

Functions in S need none of that. S finds out which of them lead to a call that may collect, and which count on their callers to hold what they are given.

## How to hold

```
with m.hold(TAGR | t), m.hold(x):                       // for as long as the block, and let go on every way out
	fill(edit m, t, x)
let was = m.held()                                      // or by hand
m.hold(x)
…
m.drop(was)
```

`with m.hold(x):` undoes what `hold` did on every way out of its block, also `try`. In `hold` stands `undone by drop(held)`, two more functions.

`m.held()` is also the name of the next place: a function that writes there, `m.b[at..+8]`, changes what is held, and S follows that.

## What S can't see

Everything is suspicious that could be an object: each `u32` and `u64`, also in a record, a sum, an array or a list, and also what was worked out with one, like `h *% 31`, `n >> 3` or `n / 10`. Only
constants, comparisons, lengths, and what a mask, a remainder or a shift makes smaller than 65,536 are numbers. If something else is one, or if somebody else holds it, say so where it gets its name.
Nobody checks that, so `laser.py held FILE` lists every place where it is said, and then the words that can go, as without them all the same is said: if one of those is wrong, nobody will notice.
It leaves each out to find that. For a large program that takes a minute or two.

| | |
| --- | --- |
| `let plain n = …`, `fn f(plain i: u32)`, `record At: plain line: u32`, `sum Kind: Num(plain n: u32), Obj(o: u32)`, `-> plain u32` | this is a number and no object. `var plain xs: u32[4]` says it of all that is ever in there |
| `Num(plain n):` in a `match`, `for plain x in xs:` | the same for one that gets its name there |
| `let it = low(m.h, t, 1) held by t` | `t` leads to it, and nobody writes something else there meanwhile. Then only `t` has to be held |
| `f(edit m, x held by t)`, `return x held by t`, `p = x held by t` | the same without a name of its own |
| `… held by m` | it is always there |
| `quiet` as the first line of a function | nothing is collected in here, although it calls something that could |
| `held self, x, f` at the top of a file | whoever calls a `pub fn` of this file from C holds what has these names |
| `held x` as the first line of a `pub fn` | the same for this one only. That is safer: the line at the top is also true for the next function with an `x`, whoever writes that |
| `held elsewhere` at the top of a file | this file is old and holds things in another way. S says nothing about it, also not about what will be wrong in it later |

**Begin with the `extern fn`s**, as the first message says if many of them have no word yet: each one that never collects and doesn't say so makes complaints at all who lead to it. If one collects only for
some of what it is given, and you know that it is given nothing of the kind, an inline function around it can say `quiet`. A field of a record is told of once, with the line where it stands: `plain` there
is one word for all who use it.

**In a new file** write `held self, x` below the `use` lines, with the names of what C hands over and holds, and build. Then go through what is told in this order, and build again after each step:
fields of records and what C hands over, as one word there does for many lines. Then what is read out of an object, `high_of(m.h, r, 1) held by r`. What is left is mostly what somebody has just made or
been given back, and that is what really has to be held.

Put `held by` where the value is read out of its holder, and not where a complaint is: then all that follows is right, too. If somebody writes something else into `t`, what was read there before is
held by nobody any more, and S says that, but only if they call it `t`, too. If another name can lead to the same object, hold what you have read.

What is put into a field of the record that collects, `m.last = t`, is held by nobody, unless the collector looks there. Then say `m.last = t held by m`.

## What is refused though it is right

S follows each name, each field, and each element of an array of at most 8, but not what a condition or a count means. So it refuses these, and there is a way around each:

- Something is made and held only `if c`, and used later only `if c`. Hold it in any case: `0` with its mark is no object.
- A loop holds one thing in each turn, and all are needed behind it. Say `xs[i] = t held by m` there, once you have seen that all of them are held.
- A function collects only if it fails, and then its caller leaves. It counts as one that always may.
- A function holds things for its caller and doesn't let them go. Say `holds a, b` and `undone by …` in it.
- A function for many types, `fn swap(edit a, edit b: T)`, is given records. S knows only of the whole record then, and not which field holds what. Swap the fields.
- `m.drop(at)` "may go up", or a function "counts on what is held at the place that it is given", if S can't tell that `at` is still below the end: a place out of a list, one that is counted by hand, `base + u64(depth) * 8`, or one from before somebody let go of `n` words. Ask for
  it anew, `let at = m.held()`, right before what you hold from there, and let go to exactly that. Count up with `+`, which stops, and not with `+%`, which can go round and lead anywhere.
- `m.place(at)` "may lie above all that is held", behind a loop that may have no turn or a function that holds some things for you. If something has to be there, hold one thing before the loop, `0` if need be. The same is said if you count up from
  the very end, `m.held() + u64(i) * 8`, before you hold what will stand there. Count behind that.
- A function is handed to one that isn't `inline`, and gives back a place of the stack. Nobody knows there which one that is. With an `inline fn` S knows which function it is, and looks at it there.
- Two records that both hold things are in one function, or two functions that hold write to different fields. S follows one stack of what is held.

## What isn't found

A wrong word of these. An object that was a float, an `i32` or bytes in between, or that was cut in two halves of 16 bits. An object that was held without the mark by which the collector knows it,
if nobody else in the program marks anything, or with a mark that somebody worked out wrong, `mark(t) | u64(1) << 48`. A place of the stack that was kept in memory or in a field called `plain`, was
worked out by bits and called `plain`, went through an `i64` or a `u16`, or was made of a constant, and that somebody writes to or lets go to. What was worked out with an object, like `t +% 16` or `t & 0xffffffc0`, counts as a part of it,
also if another object begins there. A place that you count yourself, `m.place(base + u64(i) * 8)`: if `base` is fine and something is held there, S believes the count. And whatever C does.

## A build that finds out

For all of that there is a tried build. It finds a write past the end of an object, and whoever still uses one that is gone. Say in the collector, or in any store that hands out room, what nobody may touch:

```
fn give_back(edit m: Store, at, n: u32):
	poison(m.bytes[at..+n])                            // nobody has it any more
fn room(edit m: Store, n: u32) -> u32:
	let at = next(edit m, n + (16 if tried() else 0))  // a gap behind each one, so that whoever goes too far meets it
	unpoison(m.bytes[at..+n])
	return at
```

`build store.lsr -o store.c --tried` gives C for `clang -fsanitize=address`, and there every access to such bytes ends the program, also one by C. It says where, who had closed them and how many closings
ago. In every other build these words are nothing, and `tried()` is `false`: the C is the same as without them. So a piece that isn't there stops only a tried build.

- Give a place back late. Who still has the old number of it finds the new object otherwise, and that is open.
- A read that may go too far, 16 bytes at a time up to the end of a text, is `overread(m.bytes[at..+16] as u64[2])`. Only this one read is let through.
- The sanitizer sees 8 bytes at a time: let what is closed begin at a multiple of 8.
- It finds what a run meets, and proves nothing. `ask` and `check` look at the ordinary program.

The same build says what your tests have missed. With `LASER_RUNS=FOLDER` in its environment each program leaves a file in that folder, also if it was stopped. `show FILE --runs FOLDER` puts them together:

- **Sums that went round,** `+%`, `-%` and `*%`, with their first two numbers: `typed.lsr:841  15 -% 16, 3 times`. Read them once for each new file. A hash belongs there, and a loop that asks `while j -% i >= 31` doesn't.
  `c -% '0' < 10` is left out, as it asks for both ends and is meant so.
- **Functions that never ran, and arms that nobody took.** Each is a test that is missing, a quick way that is never taken though all answers are right, or code that can go. Take a folder of its own for each way to
  run your program: one that is quick only here is hidden among the others. `--in FILE,FILE` shows only yours.
