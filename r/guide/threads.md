# Threads

[The guide](../README.md) comes first.

## Several cores

```text
for edit row, at in to by wide at once:         // each piece of `wide` bytes, on any core. It begins at `at`
	blur_row(edit row, from, at, wide)

at once:                                        // calls, side by side
	let a = sum(xs[0..<half])
	let b = sum(xs[half..<xs.len])
return a + b

for x in xs at once: counts[x] += 1             // all turns add to the same list
for x, i in xs at once:                         // the first one, whoever finds one first
	if x == key: return i
```

**`build --cores` uses the cores.** Without `--cores`, `build`, `run` and `time` do one turn after the other, as if the two words weren't there: this part of the compiler is newer than the rest, and
six reviews in a row found serious mistakes in it. So use `--cores` where the speed is worth that, and compare the answers with those of a build without it.

**`at once` never changes an answer.** `ask`, `stops` and laws see the program without these two words. So there is nothing to prove about
threads, and no lock to forget. The compiler refuses what could tell the difference, with `--cores` and without:

- **A turn changes only its own element,** and what it makes itself. It can't use the list that all of them change, also not by another name. Give it what it needs before: `let n = d.count` for a word, `read other = d.other` for another list.
- **Pieces of so many elements:** `for row, at in xs by 80:` goes through pieces of 80 elements, and `at` is the number of the first one in there. The last piece may be shorter.
- **Or it adds to something that all share, and doesn't look at it:** `n += x`, `counts[x] -= 1`, `best = max(best, x)`, `seen[k] |= bit`, `found = f(x) or found`, with `+ - +% -% *% | & ^ min max and or`, always
  the same one for the same thing. That is a word, a field, or an element of a list of words, and a function may do it with a list that it is lent. `if x > best: best = x` looks at it, so write `max`. Floats only have `min` and `max`: what they
  add up to depends on the order, so let each piece have a sum in a list of its own, and add those up. A sum that doesn't fit stops where the plain loop stops.
- **A turn that changes nothing of its own may lead out,** with `return`, `break` or `try`. The first one in the plain order counts, and what those after it have added is thrown away. They may have begun, so they can't make lists. Here the compiler takes your word for one thing: that each turn comes to an end. With `--cores`, one that never does hangs the loop, even if an earlier turn led out.
  In `for edit x in xs`, all turns run: `continue` ends one, and nothing ends the others.
- **In a block there are only calls,** also as `let x = f(…)`. With `--cores`, all that they are given is worked out before the first one begins. So what stops there is reported first then, and a `try` in there belongs in front of the block. If one changes something, no other may use it, except for another piece of the same list.
- **What has an order can't be in there,** however deep: `extern fn`, `wait`, and an `else:` for memory that ran out.
- Pieces of one list that overlap after all aren't an error. Then the calls run one after the other.
- If some turns stop, the first one in the plain order is reported.

A loop looks how long its first turns take, and wakes others only if the rest is worth it. A block always offers its calls, so go on alone when there is little to do: `if xs.len < 5000:`. `LASER_HANDS=8` sets how many threads a library built with `--cores` has, and
without it there is one for each core. In WebAssembly, and in a library for JavaScript that has lists, everything runs on one.

## Tasks

Two or more things that go on side by side, each at its own pace, and hand things to each other. A task is a function that is called again and again, each time for one turn:

```text
use line
record Video: camera: Camera, screen: Screen, full: Line[Frame], empty: Line[Frame]

fn film(edit me: Camera, edit empty: Receiver[Frame], edit full: Sender[Frame]) -> Turn:
	if not full.room(): return Turn.Rest            // nothing to do until something leaves or arrives
	var f = empty.next() else: return Turn.Rest
	draw(edit me, edit f)
	full.send(edit f) else: return Turn.Rest        // takes the frame, or leaves it in f
	return Turn.Again                               // there may be more to do at once

v.full.sender.most = 2                              // so many may wait to leave. At first there is room for none
tasks:
	film(edit v.camera, edit v.empty.receiver, edit v.full.sender)
	show(edit v.screen, edit v.full.receiver, edit v.empty.sender)
assert v.full.is_empty()                            // or somebody rested too early, or two waited for each other
```

**It means one turn at a time, in any order.** `ask` tries orders, and `stops` answers for all of them. `keep` lines above the calls say what holds between any two turns, also about messages on their way: `keep each x in v.full.way.held: …`. With `--cores` each task has a thread, and does what it would have done in one of these orders.

- **`stops` knows how many:** after `room()`, `send` can't fail, and after `any_left()`, `next` can't. It doesn't know what lies in a line after them. If a proof is about that, change the fields yourself, `to.sent.add(m)`, and `let m = from.come[from.at]` with `from.at += 1`: [one/tasks/permission](../../one/tasks/permission/permission.lsr) does it.
- **The block ends when nothing can go on:** all rest, and nothing can leave or arrive. That can't be proved, so `stops` says of each block that it may go on for ever.
- **What a task may change is lent to it alone,** and all it is lent has a name. It is looked up before the first turn, so if two of them aren't there, `--cores` may name the other one. A number is worked out once, so nobody in the block may change where it is from.
- **What was sent goes on its way between turns,** all of it at once and without a copy, when what went before has arrived. That arrives when the receiver has taken all it had. So a line holds at most three times `most`.
- **Say `Rest` only if you looked everywhere.** Who took one message says `Again`: more may have come with it, and nobody wakes you for that.
- **C belongs to one task,** also if two would call different functions. That one may wait in there, and with `--cores` the others go on. Without, all wait. What it sent just before may still lie in its half then: if the answer depends on that, say `if not full.has_left(): return Turn.Rest` first. `ask` only sees what C answers when one turn is done at a time.
- Work in equal pieces is faster with `at once`. Tasks are for what is uneven, or waits. Each has a thread that looks for work for some microseconds before it sleeps, so a block with little to do is faster without `--cores`. It has 8 MB of stack. In a library for JavaScript all of them run on one thread.

## Words that threads share

If the threads are somebody else's, in C, Rust or Swift, they come in through `pub` functions, and each is on its own. `shared` lends something that others may change meanwhile, and `shared a, b: T` lends both:

```text
pub fn count(shared n: u64) -> u64: return n.add(1)         // what it was before

pub fn put(shared r: Ring, x: u64) -> bool:                 // one thread puts in, and another one takes out
	let tail = r.tail.load(relaxed)                         // nobody else writes this one
	if tail -% r.head.load(handoff) >= r.items.len: return false
	r.items[tail % 1024].store(x, relaxed)
	r.tail.store(tail +% 1, handoff)                        // whoever loads this with `handoff` sees all that was written before
	return true
```

- **Five steps, one word at a time:** `x.load()`, `x.store(y)`, `x.swap(y)`, `x.add(y)` and `x.swap_if(old, new)`. The last three give what was there before, `add` wraps, and `swap_if` has worked if it gives `old`. Nothing else can be done with
  something shared, except `.len`, and lending it on: `put(shared r, 5)`, `count(shared r.items[3])`.
- **Without another word, all threads see all steps in one order.** `handoff` is enough to give away what was written before: `store` it, and `load` it on the other side. `relaxed` says nothing about any other word. If in doubt, write none.
- It can be a word, a record of words, or a list or array of those, and each word begins at a multiple of its size. Keep words that different threads write 128 bytes apart: `gap: u64[14]`.
- What you may change you can lend as `shared`, and afterwards it is yours again. The other way round there is no way: so what is `read` never changes under your eyes. C may keep what it is lent and
  give it to a thread, so an `extern fn` only gets what is `shared` already, and so does a `raw` function.
- `stops` takes each word that is loaded for any value at all, and so does the check that a `pub` function never stops. So what holds, holds whatever other threads do: look once, check what you got, and use that. In a law nobody else is there, and each step does just what it says, unless the law [brings somebody along](machine.md).
  No tool looks at what several threads do together. ThreadSanitizer does: `build FILE -o x.c`, and then `clang -fsanitize=thread`, as in `tests/shares.py`.
- `at once` can't use them, because it always gives what the plain loop gives.
