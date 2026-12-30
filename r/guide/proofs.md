# Proofs

[The guide](../README.md) comes first.

`stops FILE` lists what can go wrong, function by function, and `check FILE` does the same for laws. This page says how to tell them what they can't see.

**Two commands do much of it.** [`stops FILE --inputs`](#an-input-that-breaks-it) tells what can really happen from what is only not known, and [`facts FILE --write`](#lines-that-are-missing) writes the lines for the second kind.

# Which checks can fail

`ask` runs the program. `stops` hands every function to the prover instead,
each by itself, and lists the checks in it that can fail for some input:

```
tree.lsr:94 walk: 1 of 26 checks may fail
    tree.lsr:115: the number does not fit
55 of 57 functions fail no check, whatever they are given (2.8 s)
```

It is a list and not a gate. Nothing is refused because something is on it,
and every check stays in what ships. Answers are remembered, so after a change
it only asks about what the change can have touched.

A function is judged without a look into what it calls, unless that has no loop, no `edit` and no `gives`. So
what changes something is a wall, even if it is one line: say in `gives` what it does, or let it take the old state
and give the new one. What one has to know about the other is written down:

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

- A fact is a check like any other. `ask` looks at it in every run, and `stops`
  lists it if it can fail. Only `build` leaves it out.
- A fact may only look, and it may not ask its own function. `pub` functions
  and laws have no `needs`, because nobody would make sure of it.
- In `gives`, `result` is what comes back, also a part of it as in `result.at`. If the function can fail, `gives` speaks only of when it didn't.
- **`old(xs)`, `old(d.text.len)`** is what an `edit` parameter, or a field in one, was when the function began. It stands in `gives` and `keep`.
- A fact is worked out with checks too. So `result - from == n` also needs `result >= from` in front, or the line of the fact is listed.
- **A fact can say in which order things have to happen.** Keep a word of state for
  it. If every write sets `disk.loose` and every sync clears it, then `needs not
  disk.loose` on whatever writes a root means that all before it is saved.
- **Simple facts about loops are found without you.** That a number stays at or below a length or another number, never goes back, or moves by the same step in every
  turn is guessed, and what the prover can't confirm is dropped. In the walk above it finds `at <= keys.len` by itself. So write a `keep` when `stops` lists something that
  you know can't happen, and not before.
- **If functions call each other in a circle, count down.** `stops` lists them unless a number shows that they end within 1,000 calls: each of them takes `left: u32`, `needs left <= 1000`, and hands on `left`, or
  `left - 1` at least once in every circle. The name has to be the same in all of them. That works for any number of functions, and also says how much stack they take. If a circle doesn't count, or one of them
  doesn't say how large `left` can be, `stops` names it. Without such a number the stack depends on what they are given.
  If more than 8 functions call each other in a ring, as in an interpreter, that is said once for all of them.
- **Two pieces of one list, one of them to change:** `merge(m[a..<b], edit m[b..<c])` is shown to be fine if the numbers say that the pieces lie apart, also for pieces of pieces and for names of them.
  If they come from two different views of the list, nobody knows, and `let ok = merge(…) else: …` says what happens if they meet.
- **`stops FILE name`** asks about that one first. Those in its ring are only asked if they matter and are at most 32. It also says whose `gives` the answer stands on, as those
  weren't asked about.
- **One promise for each thing.** Every `gives` and `keep` is asked by itself. If a long one with many `and` "may fail" though you can't see how, make a line of each part. Often all of them are shown then, or
  you see which one isn't. The same goes for a function that does one of five things: five small functions, each with its promise.
- **To show something for whatever a function may do,** write `gives true` in it. Then the proof knows only that it gives the same for the same. That is also faster, as with a long multiplication.
- **For a script,** ask `stops FILE LAW` or `stops FILE NAME`. It ends with 0 only if all of that is proved, with 1 if anything is open, wrong or out of time, and with 2 if nobody could ask, as without a prover.
  `check` ends with 1 only for what is wrong, so it is for reading.
- **A function whose `needs` nobody can meet fails no check either.** A law that calls it with something real shows that it says anything at all.
- Every check of the finished code has to be in the question to the prover. If
  one is missing, the tool says so and gives no answer.
- *Fails no check* means: as long as what it calls keeps its word. So nothing
  can stop a program only if nothing that it can reach is on the list.
- It also lists loops and circles of calls that may never end. An end may still
  be a very long way off.
- Asked about a whole file, it also adds up the stack that the finished code
  takes, and lists who takes more than 512 KB. A second thread on a Mac has no
  more than that.
- On a busy machine, or with long facts, some answers take more than the 10 seconds that are the default. `--seconds 60` gives them more, and
  `--jobs 4` asks less at the same time. These are seconds of work, so the same question isn't asked again with the same number of them.
- It says nothing about C, or about functions that `wait`. If C calls one of
  your `pub` functions, it does not see that circle.
- A function without an answer in `--seconds` is on the list as well.

## An input that breaks it

`stops FILE --inputs` runs every function that has something on the list, with whatever `needs` and `each` allow, and shows the smallest thing that broke it. In a program like this:

```lsr
record Item: next, size: u32
record Shop: items: Item[+], last: u32

fn size_after(s: Shop, i: u32) -> u32: return s.items[s.items[i].next].size

pub fn enter(edit s: Shop): s.items.add(Item())

pub fn change(edit s: Shop, i: u32) -> u32:
	s.items[0].size = 3
	return size_after(s, i)
```

it says, beside what `stops` says anyway:

```text
shop.lsr:4 size_after: 1 of 2 checks may fail
    shop.lsr:4: there is no such element, if size_after is given s = Shop(items: [], last: 0), i = 0
shop.lsr:8 change: 1 of 3 checks may fail
    shop.lsr:9: there is no such element. C can do that: change(s = Shop(items: [], last: 0), i = 0)
```

- **`C can do that`** means that a run began at that `pub` function and came there. So this is a mistake in the program as it ships, and those are counted in the last line. C only has empty records of a kind that has a list in it, because it never looks into one. If another call has to fill it first, it says `if change is given …` and leaves it to you.
- **`if size_after is given …`** says what this function would have to be handed. Ask yourself if one of its callers can do so. If not, `needs` says it.
- No input is no proof. It means that a second or so of runs found none.
- `stops FILE change --inputs` is about one function, and shows long inputs whole.

## Lines that are missing

Most of what is on the list is a place in a list: a number that came out of a record, or was handed on by three functions. `facts FILE` follows it back, guesses `needs`, `gives`, `keep` and `each` on the way, and says which of them
hold and close something. `--write` puts them into the program:

```
3 places in lists may not be there, of 3 open checks. 5 lines close 3 of them, 3 in lists, if this is checked, because nobody vouches for what comes in there:
  shop.lsr:26: assert i < s.items.len and j < s.items.len      (3 places stand on it)
    C can break it, so that is a case of its own: change(i = 1). Write `if not (…): return …` there
  shop.lsr:3 record Shop: each i in items: i.next < items.len
  shop.lsr:7 fn put: needs i < s.items.len
```

- **The facts** are ordinary lines. `stops` asks about them as about yours, and `build` leaves them out. Whoever doubts one takes it away.
- **The `assert`** is another thing. It stands where a number comes in from C or out of a text, and it ships. So decide what should happen there. Nearly always that is a refusal and not a stop. Run your tests again after it.
- It only knows about places in lists, and only says that they are there, not that they are the right ones. Where a number means one thing in one row and another in the next, as in a tree, somebody still has to say why.
- It takes a few minutes for a program of 700 lines, and remembers its answers.

## Safety without a termination claim

`python3 -B r/laser.py safety FILE [FUNCTION ...] --seconds 10` asks a separate,
opt-in local partial-correctness question. A repeating interpreter can have no
failing checks even when it need not return. Exit zero means that the retained
local obligations close, including assertions, contracts, invariant entry and
preservation, failure paths and recursive-depth concerns. Allocation exhaustion
remains an open obligation. Stack analysis still runs for selected functions;
missing physical stack bounds are reported separately.

The report always says **reachability unknown**. It does not show that a function
entry or dispatch case was executed. An unreachable assertion or contradictory
precondition is not execution evidence. Actual native tests or exact bounded
witnesses are separate evidence. Results assume opaque callees and foreign code
honor their contracts; they do not certify the optimized executable.

The mode retains arbitrary-turn safety induction and omits loop ranking, its
progress-specific candidates and its extra next-condition pruning. A continuing
turn stops in the proof after invariant preservation. Runtime condition checks
remain in the next arbitrary turn's head. `continue`, `break` and return retain
their ordinary checks. Erased facts that depend on loops, recursion, waiting,
foreign/raw code or opaque contracts are unsupported in this bounded mode; a logical value must not be
obtained from a partial computation. Record-element facts already forbid calls.

Function-typed parameters are compile-time substitutions, not runtime function
values. Specialized erased calls still have to satisfy the transparent-helper
restriction. Local, returned and record-stored function values are unsupported;
`python3 -B r/tests/safety.py --callbacks` checks that boundary without a solver.

Safety reads and writes no remembered proof result. Ordinary `stops` and `check`
keep their total-correctness meanings and labels. Unsupported questions, missing
solvers, incomplete coverage and solver failures exit nonzero. See
[the trial](../../llp/0068.034.000-local-safety-question.rfc.md) and run
`python3 -B r/tests/safety.py` for the finite dispatch and negative controls.

## What all elements have in common

`each` says something about every element, about any two of them, or about every element of a piece. It works in `needs`, `gives`, `keep` and `assert`:

```
fn place(xs: u32[], key: u32) -> u32:                      // the number of the first element that is not smaller
	needs each a before b in xs: a <= b                     // sorted: whichever two, the one in front is not larger
	gives result <= xs.len
	gives each x in xs[0..<result]: x < key
	gives each x in xs[result..<xs.len]: x >= key
	var from: u32 = 0
	var to = xs.len
	while from < to:
		keep from <= to and to <= xs.len
		keep each x in xs[0..<from]: x < key
		keep each x in xs[to..<xs.len]: x >= key
		let mid = from + (to - from) / 2
		if xs[mid] < key: from = mid + 1
		else: to = mid
	return from
fn insert(edit xs: u32[], n: u32):                         // xs[0..<n] is sorted, and xs[n] finds its place in there
	needs n < xs.len
	needs each a before b in xs[0..<n]: a <= b
	gives each a before b in xs[0..<n + 1]: a <= b
	gives same_items(xs, old(xs))                          // nothing gets lost and nothing is there twice
	var at = n
	while at > 0 and xs[at - 1] > xs[at]:
		keep at <= n
		keep each a before b in xs[0..<at]: a <= b
		keep each a before b in xs[at..<n + 1]: a <= b
		keep at == n or at == 0 or xs[at - 1] <= xs[at + 1]
		keep same_items(xs, old(xs))
		let was = xs[at]
		xs[at] = xs[at - 1]
		xs[at - 1] = was
		at -= 1
```

- `each x, i in xs: x == from[i]` also has the number of the element. If what it says can't be worked out for an element, like `from[i]` past the end, the fact is broken there.
- **`count(xs, v)`** is how many elements are `v`, and an ordinary function: `gives result == count(text, '\n')`, `keep n == count(text[0..<i], '\n')`. **`same_items(xs, ys)`**
  says that every value is as often in one as in the other. It stands only in facts and laws. Both take words, `bool` and sums without parts.
- `stops` shows these for lists of every length. It takes seconds and not milliseconds, and most of the time you have to write only what the loop has done so far, in the words of `gives`. What it has not come to yet
  is as before, and that is found without you.
- Lanes count as well: after `let v = u8x16(text[at..+16])` the proof knows how often a value is among them. `tests/elements.lsr` has a merge, a partition, a reversal, hex digits and counts by lanes.
- `ask` looks at a few elements of a long list in each turn of a loop, and at all of them in `assert`, `needs` and `gives` as long as there are not many.
- **Give a law what it needs, and not the whole world.** Each run fills all that a law takes. A record as large as a heap gave 260 runs in five seconds, and with only the part that counted it was 33,000.
- **A law may pass by C that isn't here.** If a piece belongs to a larger program, `ask` runs without that C. A law that does come to such a function breaks there and says which one it is.
- **`doubt` separates unvisited mistakes from survivors.** Its denominator includes the selected files' mutation inventory, including functions a selected law never calls. A survivor may be equivalent on the tried inputs, or the law may ignore its effect; it alone is no bug report. Each candidate input runs against the original first, then the mutant replays those choices. This pairs generated choices and heap initialization; arbitrary foreign side effects and nondeterminism remain outside that guarantee. A discovery that cannot be replayed is reported separately and makes the command exit 2. Specializations retain separate mutation identities, and grouped findings show their names and occurrence numbers.
- **Missing C is unsupported, never a detected mistake.** `doubt` first links companion `.c` files, as `ask` does. Missing declared functions receive stopping placeholders. A law that reaches one fails; a mutant that reaches one is reported separately as unsupported and makes the command exit 2. Compile failures, native exits and incomplete native reports also fail without mutation totals. Unsupported encounters stay visible even when another input detects the same mutation. A dedicated result channel validates each worker's IDs, runner completion and original-law failure status; ordinary C stdout is diagnostic output only. No generated foreign return value stands in for a real implementation.
- **Runner limits are incomplete.** Exhausting the choice tape, step budget or call-depth budget cannot count as a detected mutation. The report preserves each limit reason and exits 2, including when another input detects that mutation. A shared worker watchdog also stops blocking supplied C: 5 to 300 seconds of wall time, scaled by the requested search, laws and assigned mutations, plus bounded reaping. Expiry gives no totals. Cleanup kills and reaps only workers this command launched; compilation and arbitrary native descendants are outside that deadline and cleanup guarantee.
- **Companion C is trusted.** It can read the reporting descriptor and token, forge a valid report or corrupt the runner. Report validation catches accidental output/protocol problems; it is not isolation from malicious native code. Replay cannot reset arbitrary C state or side effects.
- **`doubt FILE --ran 'COMMAND {}'` asks a test of your own instead of laws, in any language.** The library is built once with all small mistakes in it, and the command runs once with each that it reaches, as many at a time as `--jobs` says. So it has to draw the same each time, to end with 0 only if all is right, and to write into `TMPDIR`, which is another folder for each run. What it lists is a gap in the test, or a mistake that changes nothing, such as asking for more memory than is needed. So far it works only on a Mac.
- **Use explicit bounded states to test large heaps.** A law can enumerate offsets `0`, `4095`, `4096`, `0xffff_fffe`, `0xffff_ffff`, `0x100000000`, and the actual final byte of its array, then write and read there. This exercises those boundaries without claiming every offset or valid object graph. Sparse random heap initialization remains separate. [The public regression](../tests/doubt.py) includes a 36 GiB plus 1 MiB array, a false high-end assertion, an out-of-bounds control and real companion C. Run it with `python3 -B r/tests/doubt.py` from the repository root. These are dynamic checks; compiler optimization may remove physical memory accesses whose results it knows.


## What holds for every element

A tree is made of numbers, and nothing stops a number from leading nowhere. So a record can say what holds for the elements of its lists:

```
record Doc:
	text: u8[+]
	nodes: Node[+]
	each n, i in nodes: n.first == NONE or n.first < i      // a child comes before its parent
	each n, i in nodes: n.next == NONE or n.next < i
	each n in nodes: n.from <= n.to and n.to <= text.len
fn children(d: Doc, of: u32) -> u32:
	needs of < d.nodes.len
	var n: u32 = 0
	var at = d.nodes[of].first
	while at != NONE:
		keep at == NONE or at < d.nodes.len
		n +%= 1
		at = d.nodes[at].next
	return n
```

- **Whoever reads an element may count on it.** So `stops` shows that this walk never leaves the list, and that it ends, because the numbers only get smaller.
- **Whoever changes something has to leave it true, right away**, whether it changes an element, the list, or a word or length that a fact looks at. `ask` looks after each change, and `stops` lists the line if it can go
  wrong, with the line of the fact. Only `build` leaves it out. To change two parts of an element that belong together, put a new element there.
- **`change d:` is a block in which that need not be so.** Two lists that lead to each other can't be right after every step. In the block nobody looks at the facts of `d` and nobody counts on them,
  so `d` is only the way to its parts there: `d.nodes.add(…)`, but not `f(d)`. They have to be true wherever the block is left, also by `return`, `try` or `break`. All other checks stay.
- A function that is only lent `edit nodes: Node[]` knows nothing of the fact, so its caller is asked. Give it the whole record, or a `gives`.
- A fact looks at the element, at its number, and at words and lengths beside the list. It doesn't look at other elements and calls nothing.
- An empty list is always right. So start with one, and add children before their parents. Laws are given only records of which all this is true.

## Laws for lists of every length

`check` asks the prover about laws too. A law is only one more caller: it knows a function by its `gives`, or looks into it if it is short and has no loop.

```
sum No: Full, There, Missing
fn total(rows: Row[]) -> u64:
	var s: u64 = 0
	for r in rows: s +%= r.value
	return s
fn find(t: Table, key: u64) -> u32 or No:
	gives t.rows[result].key == key                // the number is the proof that there is one
	fails each r in t.rows: r.key != key           // and if it fails, there is none
	for r, i in t.rows:
		keep each x in t.rows[0..<i]: x.key != key
		if r.key == key: return i
	return No.Missing
law what_is_added_counts(edit rows: Row[+], r: Row):
	let was = total(rows)
	rows.add(r)
	assert total(rows) == was +% r.value
```

It says one of four things, and what to repair first if it isn't the first of them:

| | |
| --- | --- |
| *proved* | no input breaks it, for lists of any length. All functions under it are shown to fail no check, or the prover looked at every input there is |
| *all cases up to 4 elements* | the prover looked at all of those |
| *not found in N runs* | nobody knows more. If a run never got to one of its asserts, it says so |
| *not looked at* | no run got to what it asserts, so it says nothing, whatever the prover thinks of it |

- **A function that changes nothing gives equal answers for equal arguments.** So laws and facts may call it, and nobody has to know how it works. `Luck`, `secret()`, `extern`, words that threads share and `unset` memory end that,
  and NaN isn't equal to itself.
- **A function with one loop over a list is known turn by turn**: `total` above, a hash, a small state machine, *is there one*. So `keep sum == total(rows[0..<i])` and `gives result == total(rows)` can be shown,
  and what a write, an `add` or a `pop` does to it. If it only adds and takes away, a write in the middle is worked out as well. It has to be the plain form: some `var`, one `for x in xs`, a `return`.
- **`fails` says what holds when a function fails**, and `result` is then what went wrong: `fails result != No.Full or t.rows.len == t.most`. That nothing has happened is `fails t.rows == old(t.rows)`.
- What only calls long functions that say nothing of what they give is open, and `check` names them. So a law asks for `gives`, and those need `keep`: begin with the law.
- `stops` and `ask --prove` know floats too. Long chains of products and roots may take the prover too long, and then it says so.
- Laws are given lists of any length. While they run, a list moves each time it grows, what it leaves behind is spoiled, and at the end nothing may be left over.
- `Luck` is what a law and its models draw from: `any(edit luck, n)` is any number below n, and `odd(edit luck, n)` is nearly always 0.
- `wait` lets a function stop in the middle, and a law look there at its names and at where it is. A function that `wait`s can be lent a list and can't own one.
- A law can be about a heap of 4 GiB, `edit h: Heap` with a `u64[0x20000000]` in it. It is all zeros then, but for up to eight places.

## Follow an open proof

```sh
python3 -B r/laser.py stops r/examples/storage/disk.lsr --explain live
python3 -B r/laser.py stops r/examples/storage/disk.lsr replay --explain replay
```

The first command asks about the file as usual, then shows the calls under
`live`. The second asks about `replay` alone. With either command the exit
status describes the selection, including any unrelated function selected.
The added report gives one path per function, preferring the shortest recorded proof dependency. It keeps concrete
copies such as `replace[host]` apart from `replace[model]`.

Read the last edge of each path. A visible body contributes its calculation
to its caller's question. The caller's answer does not settle checks inside
that body. An opaque body hides its implementation. A `gives` or `fails` clause
is assumed on the relevant return, even when its own check is still open.
A possible call alone means the solver treatment was not recorded. A path
may be dead. Raw code, devices, foreign implementations, allocation and
public argument checks retain their usual assumptions.

Use the first open location as a starting point. A solver timeout or a
missing invariant can leave a correct function open. Run a law to look for
an actual failing input. This report reuses the existing questions and adds
no proof of its own.

The report marks calls beyond an opaque helper as downstream only.
Their own selected results can still be useful, but the helper's caller
does not look through that body. If a solver question timed out on some
checks, the report first shows a non-timeout obligation when one exists.
