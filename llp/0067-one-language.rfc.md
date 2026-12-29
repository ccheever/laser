# LLP 0067: One language from the page to the register

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Verification, Interop, Ibex
**Author:** Claude Opus 5.6, requested by Charlie Cheever
**Date:** 2026-12-22
**Related:** [One question](0065-one-question.rfc.md), [Laser O](0057-laser-o.rfc.md), [Objectives](0000.000-fire-goals.principles.md), [Blood and others](0012.010-blood-lang-and-firelang.research.md)
**Reviews:** [Neon](reviews/0067-one-language.neon.md), [Astra 6.3](reviews/0067-one-language.astra.md)

**Since then:** [LLP 0068](0068-laser-s.rfc.md) replaces this as the place to start. It keeps the aim and builds on R, not on O.

## The question and the answer

Charlie Cheever asked for the best of P, R, K and O in one language with
six properties. Neon, Astra 6.3 and I each designed one without seeing the
others' work. The three designs share a core, and I tested its riskiest parts.

[inferred] **One design can serve all six. It can't promise all six for
every program.** Speed and proof are the two that need a condition.

| Wanted | Where it stands |
|---|---|
| Lowest to highest level | Tested at both ends, in separate tools |
| Maximum control | One line for each decision. Vector and Arm64 bodies tested |
| Solid speed without tuning | Our SQL database in R averaged 0.95 of Rust's time before tuning. The worst statement took 1.34, so there is no guarantee |
| As verifiable as Rattle | For functions that O can read. Not for floats, growing memory or lock-free threads |
| Few tokens | 17,837 for that database's engine in R, 23,035 in Rust |
| Sharing JavaScript values | Reading in place was 4 to 31 times faster than copying |

**No compiler does all of this today.** The parts ran in R, in O and in
hand-written C. Joining them is the next test.

## The idea

> Between two meetings with the outside, a program is a function from values
> to values.

[inferred] Everything rests on that sentence, which is Astra's insight. A
loan ends at such a meeting. The optimizer may do anything between two of
them. A proof covers what lies between them. A test replaces what is on the
other side: a disk, a clock, or JavaScript.

```text
record Message:
	channel, author: str
	unread: bool
	time: f64
record Channel:
	name: str
	unread: u32
	latest: f64

pub fn inbox(messages: Message[]) -> Channel[]:
	var found: Map[str, Channel]
	for m in messages:
		edit c = found.at(m.channel, else: Channel(name: m.channel, unread: 0, latest: m.time))
		if m.unread: c.unread += 1
		c.latest = max(c.latest, m.time)
	return found.values.sorted(by: latest, down: true)
```

This is proposed syntax. It starts from R's, which is the shortest that we have
measured on a real program and looks like K. `pub` also writes the
TypeScript declaration.

### Five rules

1. **Everything is a value, and a loan can't be kept.** `read` and `edit`
   lend a place until its last use. A result may be a loan of an argument.
   No record or container can hold one. So there is no collector, and there
   are no lifetimes to write. Graphs use a pool and typed keys.
2. **The plain body says what a function means.** A faster one may stand
   beside it, in vectors or in instructions, and is held against it. Delete
   it and the answers stay the same.
3. **There is one kind of claim, a `bool`, and the tool says how well it is
   known:** broken, tried, proved, or proved in the instructions. A missing
   proof never stops a program from running. A check disappears only when a
   theorem says that it can't fail.
4. **A type says what a value is. A layout says where its bits are.** A
   record can be native, packed as in a file, in columns, or a JavaScript
   object.
5. **The outside is an ordinary program.** A disk can be swapped for a model
   of a bad one, and the same law asks about both.

### Taking control

| To decide | Write | Otherwise |
|---|---|---|
| Where bits lie | `record Page as packed:` | the compiler orders fields |
| Where memory comes from | `in arena` | freed with its owner |
| That nothing is allocated | `fn f(…) no alloc` | each allocation is listed |
| The vector code | `fast find:` and a body in `u8x16` | blocks of 64 turns, as in R |
| Instructions, registers | `fast find on arm64:` and a body | Clang chooses |
| That proofs are required | `demand proved` for a module | they are reported |

If the compiler can't do what a line asks, the build says so.

### JavaScript values

- A record that JavaScript passes in is read where it lies. Its shape is
  checked once, and then each field is a load.
- An object with another shape is read through the engine's ordinary
  property lookup. A getter that has run is never run again.
- A JavaScript string stays that string. Grouping by it and returning it
  copies no text.
- Loans end before anything allocates in the JavaScript heap or waits, so
  the collector can't move what is being read.
- `u64` is a `bigint`. An ordinary number is refused, never rounded.

## What I tested

[observed] On one Apple Silicon Mac under heavy load, on 2026-12-22. Times
are thread CPU time, taken in turns. [The programs](../examples/span/README.md)
can be run again.

### Reading JavaScript objects in place

Nanoseconds per object, for 1,000 objects in the real engine. **The code that
reads in place is hand-written C, standing in for a compiler.**

| | Sum two fields | Group into 40 channels |
|---|---:|---:|
| TypeScript, interpreted | 15.3 | 50.5 |
| Copy into Rust, then compute | 40.5 | 74 |
| `ibex build --aot` | 5.6 | 62 |
| **Read in place** | **1.3** | **20** |
| `ibex5-aot`, experimental | 0.61 | 7.3–10.4 |

The last row matters. Where a whole program is typed and compiled, its own
code beats lending. There the two compilers should share one native layout.

For ten objects, lending cost 5.9 ns each, because this door looks up the
field names on every call. Mixed shapes weren't measured.

### Fast loops with proved instructions

I wrote the eight small programs of LLP 0065.002 in O and raced them against
the fastest Rust we have for each. Ratios are time over Rust's time, so lower
is better. "Proved" means that Lean accepted that Clang's instructions do what
the body says. For some, I first taught O's checker a few more instructions.

| | Instructions proved | Long input | Short input |
|---|---|---:|---:|
| Find a special byte | 178 | 1.00 | 0.95 |
| Count lines | 110 | 1.01 | 1.01 |
| Sum | 94 | 1.03 | |
| Add two arrays | 99 | 0.98 | |
| Blend pixels | 143 | **1.57** | 0.81 |
| Sum chosen cells | 82 | **1.67** | **1.83** |
| Look up keys, 32 at once | **no** | **2.03** | **7.57** |
| Small interpreter | **no** | not raced | |

- **Two losses have one cause.** O can't take every other lane of two
  vectors. The same loops in C with that operation take 1.09 and 0.85 of Rust's
  time on long input. Its instructions are of a kind that O's checker already
  reads, but I haven't proved those versions.
- **The other two keep an array on the stack**, which O can't yet prove.
- **The first try was much worse: one of eight was proved.** For three, my
  loops said too little about themselves. Two used instructions that the
  checker didn't know.
- For *find*, the instructions match the body, but Lean didn't finish the
  proof that the body meets its contract. A simpler 16-byte version is proved.

### One claim at several strengths

[observed] Inserting into a sorted page, with a law that says the result is
sorted and holds the same keys plus one:

| Question | Answer | Time |
|---|---|---:|
| Did any run break it? (R) | no, in 1.83 million runs | 3 s |
| Can it break on a page of 8? (R) | no, all cases | 12.8 s |
| Would it notice a mistake? (R) | 14 of 15, and the last is harmless | |
| Can it break at all? (O) | no, after I added two loop facts | |

The law cost 173 tokens beside 211 of code.

### A bug that all three of us made

[observed] Each of us wrote a small durable log. Neon called recovery of
every acknowledged record proved "unconditionally". I put all three on a
model of a disk whose sync can fail.

**All three lost an acknowledged record, within 21 runs.** A sync fails, but
the cache keeps the new bytes and counts them as saved. The process
restarts, reads them, trusts them and builds on them. Then the power goes.
Astra had written down an assumption that rules this out, and its log holds
under it. The repair is to write again and sync whatever was read on opening.
It survived 3.7 million runs.

[inferred] Proofs wouldn't have helped, since the mistake was in what we
believed about disks. The model has to be a shared library.
[Blood's simulated disk](0012.010-blood-lang-and-firelang.research.md#a-disk-that-fails-on-purpose)
lacks this failure too.

## Compared with Rattle

| | Rattle | This design |
|---|---|---|
| Theorem reaches | a whole x86-64 Linux program | one function's Arm64 instructions, in O |
| Heap, floats, threads | yes | not proved |
| Foreign code | the theorem is lost | that function is labelled |
| Failing disks | not covered | tried, on a model |
| Strength of each result | proved or not | shown for each function |

[inferred] So it isn't "as good or better" yet. It asks less work for the
functions it covers and says more about the outside. Rattle's theorem is
still wider.

## Where we disagreed

| Question | Neon | Astra | Here |
|---|---|---|---|
| All six properties? | 65 of 100 | 0 as guarantees, 25 as goals | Not as guarantees |
| Where control is written | in a second body | in lines apart from the code | beside the function, by name |
| Loan that can't be shown safe | refused | checked as it runs | refused; use a pool |
| Loops | any | library loops only, in its second design | any, but the library's come with proofs |
| Size of the tools | 28,000–32,000 lines | 65,000–90,000 | nearer Astra's |

Neon and Astra both named proof as the property most likely to fail. I had
named reading JavaScript objects in place, which then passed. From Astra I took
the central sentence, the JavaScript string and the rule about getters. Neon
and I both vectorize before Clang, so that the instructions stay provable.
Neon's second design is the fallback below.

Astra's own test says to abandon the idea if two of eight loops take more
than 1.25 times Rust's time. **O fails that test today**, with three. With
the missing lane operation it would be one, plus the interpreter, which wasn't raced.

## What to do next

**Update, 2026-12-22:** the test below has run, and all four conditions hold.
[LLP 0067.000](0067.000-one-source-tested.research.md) has the results,
their limits and the next step. What follows is as it was before the test.

[inferred] Don't start a sixth language yet. Test the one claim that nobody has
tested: **one source, all the way through.** Feed R's syntax to O's checker,
add the lane operation and stack arrays, and run the same eight programs.

Go on only if all of these hold:

1. All eight run from one source. At most one takes more than 1.25 times
   the time of the fastest Rust.
2. At least seven have proved instructions.
3. The page insert is proved from that source with at most ten added lines.
4. The compiler, not hand-written C, reads JavaScript objects at least three
   times faster than copying.

If 1 or 2 fails, use Neon's second design. Clang's output stays unproved,
and a small verified code generator handles only the hot loops.

K stays the main line until then. Its TypeScript bridge would be the third
part to join.

## Decisions for Charlie

1. **Is "proved where possible, labelled elsewhere" enough** for
   the Rattle requirement? I recommend yes. The alternative is to build
   proofs for heap, floats and threads first.
   [LLP 0067.000](0067.000-one-source-tested.research.md#going-further) says what going further takes.
2. ~~Should this test go ahead, with those four conditions?~~ [confirmed]
   Yes, Charlie Cheever, 2026-12-22.

## Review

Neon and Astra 6.3 answered once each, on 2026-12-22, without access to the
repository. Neither has seen this document. I wrote my own answer before
reading theirs, and I am the author here, so there is no separate Opus
review. Nobody has accepted this Draft.
