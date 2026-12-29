# LLP 0067 panel answer — Neon

**Reviewer:** Neon (`google/gemini-4-neon` through OpenRouter), extra high reasoning effort
**Date:** 2026-12-22, 14:42 to 14:51 local time
**Method:** One pass. Both seats got the same message and saw no other seat's answer. They had no access to the repository. They answered the request, not LLP 0067, which was written afterwards.
**Outcome:** 65 out of 100 that its best design has all six properties. The proofs are the most likely to fail. This answer does not accept the Draft.
**Redactions:** None. Headings are two levels lower here than in the answer.
**SHA-256 of the answer:** `fdad204485c24d09565b1fd09dcd21e01f8b64de2d155be83ae8a10f64932708`
**SHA-256 of the request:** `20a26270eccec996b54c4ec7b0f0cdd028f8b52a5247bde11b7f392b85074014`

## The request, in full

> You are one member of a small panel. Do not spawn agents, clone anything, run remote
> commands or edit files. Everything you need is in this message, so do not look for other
> files. Other members get exactly this message. You will not see each other's answers.
>
> # What we want from you
>
> **The design of one systems language that takes the best of four experiments and has all
> six properties below at once.** We build an experimental language and its tools. AI agents
> write and change nearly all of the code in it. People review tests, rules and reports, and
> not code.
>
> A list of everybody's features under a new name is worthless to us. We have already seen
> that a merger grows without end. We are looking for a **small number of rules from which
> the six properties follow**, so that one rule pays for several of them. If you have two or
> three ideas whose *central rule* differs, give them all, best first. If two of the
> properties cannot be had together, say so and say what you would give up.
>
> ## The six properties
>
> 1. **Range.** One dialect from the lowest level to the highest: an interpreter loop, a
>    garbage collector's heap, a vector kernel and a database page at one end. At the other
>    end application logic, with growing lists, maps, text, functions passed as values, and
>    work that waits for a disk or a network.
> 2. **Control on demand.** An author may take over any one decision, and only that one:
>    layout, where memory comes from, whether a check stays, how a loop is vectorized, which
>    register, which instruction. All others stay with the compiler. Giving a decision back
>    changes no answer.
> 3. **A solid floor.** Code that nobody tuned runs about as fast as plain optimized Rust, and
>    never falls off a cliff.
> 4. **Verifiable, as well as Rattle or better.** Rattle is a verified Rust-like language with
>    a proof kernel. It proves full behaviour, for all inputs, down to the bytes of the
>    executable, also for unsafe code, a heap, threads and floats. Its costs: zlib took 800
>    lines of specification and 1,800 of proof for 1,000 lines of code, it runs on x86-64
>    Linux only, its guide says to "expect twenty runs or more", no theorem remains once
>    foreign code is linked in, and it says nothing about stack, memory, time or what a disk
>    holds after a crash. We want guarantees of equal strength for much less effort.
> 5. **Few tokens.** For writing, for reading, for proofs and for messages.
> 6. **Values shared with JavaScript and TypeScript extremely cheaply**, both ways, with our
>    own JavaScript engine, described below. Not only byte arrays. Ordinary objects, arrays,
>    strings and numbers too.
>
> Besides: a program that works is never refused, builds are faster than Rust's (about 100 ms
> from an edit to a run), and no tracing collector, no lifetime parameters, no macros or
> build scripts that run code.
>
> # The four experiments
>
> **P**, the prover's language. Looks like Rust with contracts (`needs`, `gives`, `keep`,
> `clean`). Refuses what it cannot prove, and removes every check that it did prove. A 2,259
> line SQL database engine is written in it, and it is proved that no input can stop it (all
> 128 functions in 1.3 s, about 60 lines of facts). Its best part is control: one can pin a
> register, replace one instruction, a loop or a function, on six targets, and the linked
> instructions are checked against the source. It can also propose a vector body for a plain
> `scan` and prove it. Its worst part is size: 154,000 lines of tools, 32 commands, fifteen
> checkers.
>
> **R**, one question: *can this `assert` fail?* One day old. Looks like Python with
> TypeScript's types. A program is ordinary code, every check stays in, nothing is refused
> for want of a proof. A **law** is a function whose arguments may be anything. `ask` searches
> for an input that breaks it and makes that input small. `doubt` plants mistakes and lists
> those that no law notices. `stops` lists every check that can still fail, using a bounded
> model checker on one function at a time. The outside (a bad disk, for example) is an ordinary
> program that a law puts beside yours. The same database takes 1,438 lines and 17,800 tokens,
> against 27,300 in P and 23,000 in Rust. On average it is 10% faster than the Rust version, up
> to 10% slower on scans. Eight small kernels were up to 2.7 times slower than the best Rust
> with vector instructions. R has no heap, no floats, no threads and no machine code.
>
> **K**, the working one. Indentation, `record`, `sum`, `and or not`, `Slice[u8]`, effects
> (`no_gc`, `fuel`), certificates checked in Lean. It has the bridge to our JavaScript engine:
> a K module can import a TypeScript module and the other way round, types are generated both
> ways, small flat records are copied, bytes are lent and detached on return.
>
> **O** (its best variant), the theorem machine. Refined types (`Ix[n] = u32 | self < n`), so
> that an index carries its bound and needs no check. Views are lent and cannot be stored, so
> **in the logic a view is a value: a length and a function from positions to integers. There
> are no addresses.** Each function becomes a pure function in Lean, and Lean's kernel checks
> one theorem for each: it never faults and keeps its contract. All 397 functions of 64 example
> programs are proved, with 223 contract lines and no proof written by hand, in 654 s from
> nothing. In a *pinned* build the instructions that Clang chose are read back and proved to do
> what each function says, for 392 of 398 functions, 185 of them with loops. A machine body
> written by hand is proved equal to the plain one in the same way. Two ports of real code, timed
> by themselves, are faster than the shipping Rust on all nine workloads, proved build included. 1,002
> modules: 50 to 70 ms from an edit to an executable. It has no allocator, no I/O and no
> laws over views. Pinned builds cannot vectorize by themselves.
>
> # What we have learned
>
> - **Checkers refused right programs.** All 26 refusals that we could trace were of programs
>   that worked. That was the whole gap to Rust in one blind trial of writing speed.
> - **Checkers passed wrong programs.** One wrong program met all 71 of its proof goals.
> - **A second version of the answer caught those**: an example, a law, the old version, a
>   simulated disk.
> - **The real mistakes** were about the outside and about state that lasts: a sync shared by
>   two steps, a commit lost after a failed sync, a reply that counted twice, stale state.
> - **New notation has at best tied Rust** in writing speed. It won when the author wrote less
>   program: only a rule, or a call to a library that owns the loop.
> - **Speed came from the algorithm and the layout.** Of 93 speedups that were kept, half
>   changed the inside of one function, a third what a call takes or returns, one in six the
>   layout. Two were about registers. About ten needed vector instructions or whole words.
> - **What the checks cost:** all checks together 8% on average in the database, 19% at worst.
>   Clang makes no vectors of a loop with a check in it. R now runs blocks of 64 turns with
>   the checks gathered in a flag and falls back to the plain loop. That took plain loops to 0.02
>   to 0.42 of their time.
> - **Proof tools are wrong in the reading, not in the proof.** Of more than 100 wrong verdicts
>   found across these projects, most came from translating the program wrongly, or from a
>   question that nobody asked. In the one test of it, replaying certificates caught none of eight.
> - **Syntax trial**, 144 programs by three models: four syntaxes tied for correctness.
>   Indentation saved 8% of the tokens, plain spelling (`and`, `x[i]`) 11%, tight spacing and
>   short guards 22% more, half-open loops, fill and copy operations another 10%.
> - **Indentation:** of 2,452 lines moved by one tab, 15 gave another program without a word.
>
> # Our JavaScript engine
>
> - An interpreter and an ahead-of-time compiler. **The AOT compiler emits C and uses Clang, as
>   our language does.** A newer prototype works out the types of a whole TypeScript program
>   and gives objects fixed layouts with plain integers and doubles, and beats Bun and Node on
>   two applications.
> - A value in a register is 64 bits, NaN-boxed. In the heap a slot is 32 bits: a 29-bit
>   integer, a boxed double (a pointer to 16 bytes), or an offset into one contiguous region of
>   memory, the *cage*. An object is a 16-byte header with its shape number, then its slots in
>   the order of the shape. An array points to a store of 32-bit slots, or of plain doubles.
> - Strings are one byte (ASCII or Latin-1) or two bytes (UTF-16) per unit, flat, sliced or a
>   rope. Our own text is UTF-8.
> - The collector moves objects, in a nursery and in the old generation. It can only run at an
>   allocation or a call that allows it. Storing a non-integer number in a slot allocates.
> - Programs may have getters, proxies, changed prototypes and holes in arrays. A shape number
>   rules all of these out for one object. Programs also run on fuel and may be paused.
> - Calls today: 3 to 6 ns for a leaf with numbers, a string or bytes. About 14 to 33 ns
>   for a general host call. A serializer that walks objects field by field copies the rest.
> - It has pinned, reference-counted memory outside the heap: shared bytes, tables of records
>   (*slabs*) that TypeScript reads through views, and buffers that are written on one side and
>   then published to the other.
> - Measured elsewhere: a call from Bun's compiled code straight into our machine code costs
>   as much as a call to compiled TypeScript, 4 ns, against 50 ns through Node-API. A batch of
>   work in one call wins. A faster inner loop alone does not pay for a call.
>
> # Tensions that your design has to settle
>
> 1. O and P remove a check once it is proved, and then a wrong prover makes an unsafe program.
>    R never does, and pays 8%. Which, and when?
> 2. "Never refuse a working program" against "this must be proved before it ships".
> 3. High-level code wants values that grow and somebody who frees them. Low-level code wants to
>    see every allocation. No collector, no lifetimes. What does an author write in each case?
> 4. What happens to graphs, caches, an engine's own heap, and other things that point to each
>    other?
> 5. A theorem about the source, Clang's optimizer, and vectors in the machine code: today we
>    get any two of the three. How do we get all three, or what do we say instead?
> 6. Threads. Rattle proves them. None of ours has them.
> 7. A JavaScript object is untyped, moves, and can be changed by anybody between calls. What
>    exactly may our language do with one without copying it, and what does the proof say?
> 8. How do you keep this from growing to 154,000 lines? Name what you leave out.
>
> # Five small programs
>
> Write them out in your syntax, as an author would, with nothing hidden. Pseudocode is worth
> nothing here.
>
> - **W1. High level.** From a list of messages (channel name, author, unread flag, time) make the
>   unread count and the latest time for each channel, ordered by latest first. The names are
>   text of any length. TypeScript calls it with its ordinary array of objects and gets back
>   an ordinary array of objects.
> - **W2. Low level.** The position of the first quote, backslash or control byte in a text, or its
>   length. First the plain version. Then the same with 16 bytes at a time. Then with an
>   instruction chosen by hand for Arm64. Say what holds the three together.
> - **W3. Proof.** Find the place of a key in a sorted page of a database, and insert it there if
>   there is room. State what an author writes to have it proved that the page stays sorted, holds
>   the new key and has lost none. Say what the tool does by itself.
> - **W4. The outside.** Append a record to a log and sync. A sync can fail, and the machine can
>   stop anywhere. After it opens again the log holds every record that was acknowledged.
> - **W5. Memory.** A cache of at most 1,000 decoded images with a limit in bytes, that throws out
>   the one used least recently. Values are lent to a caller while it draws.
>
> # How to answer
>
> At most 3,500 words. For your best idea:
>
> 1. **The central rules**, at most five, and for each the properties it pays for.
> 2. **Everything that an author has to know**, on half a page. Then the levels of control, each
>    with the one line of syntax that takes it over.
> 3. **W1 to W5**, written out, in as few tokens as you can without making them hard to read.
> 4. **What is proved, by whom, and what is trusted**, compared with Rattle honestly, row by row.
> 5. **JavaScript**: exactly what happens for an object, an array of objects, a string, a number and
>    a returned list, when the caller is interpreted and when it is compiled ahead of time.
> 6. **The eight tensions**, one or two sentences each.
> 7. **What you leave out**, and your guess of the size of the tool in lines.
> 8. **The weakest assumption**, and the smallest experiment that could kill the design within a
>    day, with the number that would kill it.
>
> For any further idea: its central rule, what it does better than the first, what it does worse,
> and one program that shows the difference. Then two short answers. How sure are you, from 0 to
> 100, that your best idea gives all six properties? Which property is most likely to fail?
>
> Skip praise and introductions. If you are unsure of something, say so.

## The answer

### Best Design

#### 1. The five central rules

1. **Value semantics with second-class views (`ref` / `mut` / `own`).** Every storable value has one unique owner and drops deterministically at scope exit (no tracing GC). Cyclic or aliased graphs live in contiguous tables (`[T; N]`, `List[T]`) indexed by integers, not raw pointers. Views (`ref` shared, `mut` exclusive) can be passed and returned—bound lexically to the call's borrowed inputs, freezing them until the view's last use—but never stored in records, collections, or escaping closures. No lifetime parameters.
   - *Pays for:* **Verifiability** (no addresses or aliasing in logic; functions remain pure value transitions as in O), **Range** (growing `List`/`Map`/`Str` drop automatically; low-level structures use dense tables), **Solid floor** (no GC pauses; non-aliasing frees Clang), **Few tokens** (zero `'a` annotations), **JS sharing** (views cannot escape a `no_gc` call).

2. **Total checked semantics; optimization and machine code are equivalence-checked refinements (`alt`).** Every check (bounds, overflow, narrowing, budget) has a defined trap (`fail`); there is no UB and a working program is never refused. Default builds emit C to Clang in ~60 ms with checks kept and automatic 64-lane speculative vectorization (R's check-mask + scalar fallback). Any stronger decision—explicit SIMD, hand-picked instructions, check elision—is written as an `alt` refinement. Check removal and `alt` bodies are never trusted to a source-level prover; shipping verification (`prove`) checks **Core IR equivalence** (source ≡ vector/alt IR) and **binary translation validation** (linked machine bytes ≡ Core IR, as in O), certified by Lean's kernel.
   - *Pays for:* **Control on demand** (deleting any control line changes no answer), **Solid floor** (speculative vectors without proving), **Verifiability** (Clang and frontend proof-readers are out of the TCB; resolves the source-theorem/Clang/vectors trilemma), **Range** (high-level logic and Arm64 instructions coexist).

3. **One Core IR, one question (`assert` / `law`).** Type refinements (`u32 | self < n`), contracts (`need`, `give`, `keep`), resource bounds, and behavioral `law`s all lower to assertions over one ~15-op SSA Core IR. The same `law` drives fuzzing/shrinking/DPOR (`ask`), mutation testing (`doubt`), bounded per-function checking (`stops`), and full SMT+Lean proofs (`prove`).
   - *Pays for:* **Verifiability** (`doubt` catches vacuous specs; differential execution of `ask` on binary vs. Core IR interpreter catches translator misreads), **Few tokens** (no separate test, spec, or proof DSL).

4. **Explicit capabilities (`alloc`, `io`, `js`, `fuel`), ambient by default.** Side effects and resources are capability parameters—threaded implicitly in ordinary code, banned with `pure` / `no_alloc` / `no_gc`, or swapped in one line with `using Cap = impl`.
   - *Pays for:* **Range** (high-level code allocates and awaits I/O freely; low-level code sees or forbids every allocation), **Control on demand** (swap memory source locally), **Verifiability** (crashing disks, networks, memory/stack/time budgets are ordinary deterministic programs in a `law`), **JS sharing** (`no_gc` statically forbids JS allocation/callbacks while reading raw cage memory).

5. **Shared JS cage representation and unified Clang AOT ABI.** Exported `record` layouts match the JS engine's 32-bit-slot cage shapes (interpreted) or fixed unboxed C structs (whole-program AOT TS). Under `no_gc`, JS objects, dense arrays, and flat ASCII strings are read directly in-cage after a shape check; outputs allocate directly in the JS nursery or pinned slabs through the same Clang backend.
   - *Pays for:* **JS sharing** (zero-copy reads; ~4–15 ns calls), **Solid floor** (no serialization cliff), **Few tokens** (zero marshaling code).

---

#### 2. Everything an author has to know

- **Syntax:** 2-space indentation after `:`, single-line guards (`if c: stmt`), plain keywords (`and`, `or`, `not`, `in`), half-open ranges (`0..n`), built-in bulk ops (`copy`, `fill`, `copy_within`). Unsigned integers widen cleanly to `usize` for indexing (bounds-checked); narrowing casts (`u32(x)`) trap on overflow.
- **Types:** Scalars (`u8..u64`, `i32`, `i64`, `usize`, `f64`, `bool`), fixed arrays `[T; N]`, slices `[T]`, owned collections (`List[T]`, `Map[K,V]`, `Str` UTF-8), records (`type`), tagged unions (`sum`), optionals (`T?`), `Result[T,E]` with postfix `?`, vector types (`v16u8`, `v8u16`, ...).
- **Modes:** Function parameters default to read-only `ref` views (`x: T`; scalars copy). `mut x: T` borrows exclusively (call sites write `mut`). `own x: T` moves ownership. Returning `ref T` freezes borrowed inputs until the result's last use. Non-escaping closures (`|a| ...`) borrow views with zero allocation; `own |a| ...` moves captures.
- **Effects & concurrency:** Ordinary functions implicitly have `alloc`; `pure` forbids all capabilities; `uses Cap` declares explicit I/O, `js`, or `async` capabilities. `par` / `par_for` fork-join over `ref` or disjoint `mut` slices with zero data races; cross-thread state uses `Chan[own T]`, `Shared[T]` (locked value with `keep` invariant), or `Atomic[T]`.
- **Verification workflow:** `run` / `build` compile in ~60 ms and never refuse working code. `ask` finds small counterexamples (including thread schedules and simulated I/O); `doubt` mutates code to expose weak laws; `stops` lists checks that can still trap; `prove` verifies laws and `alt` bodies down to linked machine bytes.

**Levels of control (each taken over by one line; deleting it preserves semantics):**

| Decision | Line of syntax |
|---|---|
| Layout / alignment / JS shape | `@repr(packed)` / `@repr(align(64))` / `@repr(js)` on `type` |
| Memory source / no allocation | `using alloc = arena` (or `pure` on `fn`) |
| Check elision | `@unchecked` inside `alt` (accepted only when `prove` certifies it) |
| Loop vectorization | `alt f @simd:` (explicit `v16u8` body; `@vec(off)` disables speculative SIMD) |
| Register pinning | `@reg(x0) var acc: u64 = 0` inside target `alt` |
| Instruction selection | `let n: v8u8 = asm("shrn {out:v}.8b, {m:v}.8h, #4", m)` inside `@arm64` `alt` |

---

#### 3. Five small programs (W1–W5)

##### W1. High level

```
pub type Msg:
  channel: Str
  author: Str
  unread: bool
  time: f64

pub type Summary:
  channel: Str
  unread: usize
  latest: f64

pub fn summarize(msgs: [Msg]) -> List[Summary]:
  var out: List[Summary] = []
  var idx: Map[Str, usize] = {}
  for m in msgs:
    if let i = idx.get(m.channel):
      out[i].unread += usize(m.unread)
      if m.time.total_gt(out[i].latest): out[i].latest = m.time
    else:
      idx[m.channel.copy()] = out.len
      out.push(Summary(m.channel.copy(), usize(m.unread), m.time))
  out.sort_by(|a, b| b.latest.total_cmp(a.latest))
  return out
```

`pub` exports TypeScript definitions and generates the JS bridge automatically; `idx.get(m.channel)` borrows `ref Str` with zero allocation on repeat channels.

##### W2. Low level

```
pure fn is_esc(b: u8) -> bool:
  return b < 0x20 or b == '"' or b == '\\'

pub pure fn scan_esc(s: Str) -> usize:
  let b = s.bytes
  for i in 0..b.len:
    if is_esc(b[i]): return i
  return b.len

alt scan_esc @simd:
  let b = s.bytes
  var i: usize = 0
  while i + 16 <= b.len:
    let v = v16u8.load(b[i..i + 16])
    let m = (v < v16u8.splat(0x20)) | (v == v16u8.splat('"')) | (v == v16u8.splat('\\'))
    let bits = m.movemask()
    if bits != 0: return i + usize(bits.ctz())
    i += 16
  for j in i..b.len:
    if is_esc(b[j]): return j
  return b.len

alt scan_esc @arm64:
  let b = s.bytes
  var i: usize = 0
  while i + 16 <= b.len:
    let v = v16u8.load(b[i..i + 16])
    let m = (v < v16u8.splat(0x20)) | (v == v16u8.splat('"')) | (v == v16u8.splat('\\'))
    let narrow: v8u8 = asm("shrn {out:v}.8b, {m:v}.8h, #4", m)
    let nib = u64.from_bits(narrow)
    if nib != 0: return i + usize(nib.ctz() >> 2)
    i += 16
  for j in i..b.len:
    if is_esc(b[j]): return j
  return b.len
```

**What holds the three together:** `scan_esc` is the sole behavioral specification; each `alt` automatically spawns the obligation `forall s, alt(s) == scan_esc(s)`. In dev, `ask` fuzz-compares both `alt`s against `scan_esc` on edge lengths (`0, 15, 16, 17, ...`). In `prove`, SMT+Lean proves `@simd ≡ scan_esc` over Core IR, and the binary validator lifts the linked Arm64 machine code (including `shrn.8b`, which packs each 0x00/0xFF lane into a 4-bit nibble) to bitvectors and proves `@arm64_bytes ≡ scan_esc`. Deleting either `alt` restores the plain body with identical results.

##### W3. Proof

```
const CAP: usize = 256

pub type Page:
  n: u16
  keys: [u64; CAP]
  keep usize(n) <= CAP
  keep sorted(keys[0..n])

pure fn sorted(a: [u64]) -> bool:
  return all i in 0..a.len.sat_sub(1): a[i] < a[i + 1]

pure fn has(a: [u64], k: u64) -> bool:
  return any i in 0..a.len: a[i] == k

pub pure fn find(a: [u64], key: u64) -> usize:
  need sorted(a)
  var lo: usize = 0
  var hi: usize = a.len
  while lo < hi:
    let mid = lo + (hi - lo) / 2
    if a[mid] < key: lo = mid + 1
    else: hi = mid
  return lo

pub pure fn insert(mut p: Page, key: u64) -> bool:
  let pos = find(p.keys[0..p.n], key)
  if pos < usize(p.n) and p.keys[pos] == key: return true
  if usize(p.n) == CAP: return false
  p.keys.copy_within(pos..p.n, pos + 1)
  p.keys[pos] = key
  p.n += 1
  return true

law insert_spec(p: Page, key: u64, k: u64):
  var q = p
  let ok = insert(mut q, key)
  let after = q.keys[0..q.n]
  let before = p.keys[0..p.n]
  assert sorted(after)
  if ok: assert has(after, k) == (has(before, k) or k == key)
  else: assert q == p
```

**Author writes:** the `keep` invariants on `Page`, `need sorted(a)` on `find`, and the 6-line `law insert_spec`—zero loop invariants and zero proof scripts.
**Tool does itself:** (1) synthesizes the binary-search invariant (`lo <= hi <= a.len`, elements `< lo` are `< key`, `>= hi` are `>= key`) and variant (`hi - lo`); (2) proves absence of all traps (bounds, overflow, `copy_within` range) and `Page.keep` preservation; (3) discharges `insert_spec` via SMT and certifies the proof term in Lean's kernel; (4) validates the linked machine bytes against Core IR, safely dropping bounds checks inside `find`/`insert`; (5) runs `doubt` to confirm every code mutation breaks `insert_spec`.

##### W4. The outside

```
cap Disk:
  fn read_all() -> Result[List[u8], Err]
  fn write_at(off: usize, data: [u8]) -> Result[(), Err]
  fn truncate(len: usize) -> Result[(), Err]
  fn sync() -> Result[(), Err]

pub type Log:
  end: usize
  recs: List[List[u8]]

pub fn open() -> Result[Log, Err] uses Disk:
  let raw = Disk.read_all()?
  var recs: List[List[u8]] = []
  var pos: usize = 0
  while pos + 8 <= raw.len:
    let n = usize(raw.get_u32(pos))
    let tag = raw.get_u32(pos + 4)
    if pos + 8 + n > raw.len: break
    let body = raw[pos + 8..pos + 8 + n]
    if crc32(body) != tag: break
    recs.push(body.copy())
    pos += 8 + n
  return Ok(Log(pos, recs))

pub fn append(mut log: Log, rec: [u8]) -> Result[(), Err] uses Disk:
  if rec.len > usize(u32.max): return Err(TooBig)
  var frame = List[u8].with_cap(8 + rec.len)
  frame.put_u32(u32(rec.len))
  frame.put_u32(crc32(rec))
  frame.extend(rec)
  Disk.write_at(log.end, frame)?
  Disk.truncate(log.end + frame.len)?
  Disk.sync()?
  log.end += frame.len
  log.recs.push(rec.copy())
  return Ok(())

type BadDisk:
  durable: List[u8]
  pending: List[u8]
  fail_at: [bool]
  crash_at: usize
  flush_on_crash: bool
  step: usize
  crashed: bool

fn tick(mut d: BadDisk) -> bool:
  d.step += 1
  if d.step == d.crash_at: d.crashed = true
  return d.crashed

impl Disk for BadDisk:
  fn read_all() -> Result[List[u8], Err]: return Ok(self.pending.copy())
  fn write_at(off: usize, data: [u8]) -> Result[(), Err]:
    let hit = tick(mut self)
    let n = if hit: data.len / 2 else: data.len
    if off + n > self.pending.len: self.pending.resize(off + n, 0)
    copy(mut self.pending[off..off + n], data[0..n])
    if hit: return Err(Crash)
    return Ok(())
  fn truncate(len: usize) -> Result[(), Err]:
    if tick(mut self): return Err(Crash)
    self.pending.resize(len, 0)
    return Ok(())
  fn sync() -> Result[(), Err]:
    let i = self.step
    if tick(mut self):
      if self.flush_on_crash: self.durable = self.pending.copy()
      return Err(Crash)
    if i < self.fail_at.len and self.fail_at[i]: return Err(IoFail)
    self.durable = self.pending.copy()
    return Ok(())

law log_durable(ops: [List[u8]], fails: [bool], crash_at: usize, flush: bool, torn: [u8]):
  var d = BadDisk([], [], fails, crash_at, flush, 0, false)
  var log = open() using Disk = d | unwrap
  var acked: List[List[u8]] = []
  for rec in ops:
    if append(mut log, rec) using Disk = d is Ok(()): acked.push(rec.copy())
    if d.crashed: break
  d.durable.extend(torn)
  d.pending = d.durable.copy()
  d.crashed = false
  let re = open() using Disk = d | unwrap
  assert re.recs.len >= acked.len
  for i in 0..acked.len: assert re.recs[i] == acked[i]
```

Because `append` writes at `log.end` and advances `log.end` only after `sync` succeeds, failed syncs are overwritten by subsequent appends and durable bytes `< log.end` are never altered—proving recovery of every acknowledged record unconditionally, even across torn tails and post-sync pre-ack crashes.

##### W5. Memory

```
const MAX: usize = 1000
const NONE: u16 = 0xFFFF

pub type Image:
  w: u32
  h: u32
  pixels: List[u8]

type Slot:
  prev: u16
  next: u16
  key: Str
  img: Image

pub type Cache:
  max_bytes: usize
  used_bytes: usize
  count: u16
  head: u16
  tail: u16
  free: u16
  index: Map[Str, u16]
  slots: [Slot; MAX]
  keep usize(count) <= MAX
  keep used_bytes <= max_bytes
  keep index.len == usize(count)

fn unlink(mut c: Cache, i: u16):
  let p = c.slots[i].prev
  let n = c.slots[i].next
  if p != NONE: c.slots[p].next = n else: c.head = n
  if n != NONE: c.slots[n].prev = p else: c.tail = p
  c.slots[i].prev = NONE
  c.slots[i].next = NONE

fn push_front(mut c: Cache, i: u16):
  c.slots[i].prev = NONE
  c.slots[i].next = c.head
  if c.head != NONE: c.slots[c.head].prev = i else: c.tail = i
  c.head = i

fn evict(mut c: Cache, i: u16):
  unlink(mut c, i)
  c.used_bytes -= c.slots[i].img.pixels.len
  c.index.remove(c.slots[i].key)
  c.slots[i].img.pixels.clear()
  c.slots[i].next = c.free
  c.free = i
  c.count -= 1

pub fn get(mut c: Cache, key: Str) -> ref Image?:
  let i = c.index.get(key) | else: return none
  if i != c.head:
    unlink(mut c, i)
    push_front(mut c, i)
  return some(ref c.slots[i].img)

pub fn put(mut c: Cache, key: Str, img: own Image) -> bool:
  let sz = img.pixels.len
  if sz > c.max_bytes: return false
  if let old = c.index.get(key): evict(mut c, old)
  while usize(c.count) == MAX or c.used_bytes + sz > c.max_bytes:
    evict(mut c, c.tail)
  let i = c.free
  c.free = c.slots[i].next
  c.slots[i] = Slot(NONE, NONE, key.copy(), img)
  push_front(mut c, i)
  c.index[key.copy()] = i
  c.used_bytes += sz
  c.count += 1
  return true

// Caller drawing while lent (zero copy, zero lifetimes):
// if let img = get(mut cache, name): draw(img) // cache is frozen until draw finishes
```

---

#### 4. What is proved, by whom, and what is trusted vs. Rattle

| Dimension | Rattle | Our design |
|---|---|---|
| **Full functional correctness down to executable bytes** | Proved to x86-64 ELF bytes via proof kernel. Cost: ~1.8× code in manual proof + 0.8× spec; 20+ runs. | Source `law`/contracts proved by SMT → checked by Lean kernel; linked x86-64 & Arm64 bytes proved ≡ Core IR by binary translation validation → checked by Lean kernel. Cost: ~0.1–0.2× lines of `law`/`keep`/`inv`, no manual tactics. *Gap:* if Clang reshapes a loop beyond validation, either supply `alt` or keep checks on that function. |
| **Memory & trap safety** | Proved absent (unsafe via separation logic). | Holds *even unproved* via retained runtime checks; zero UB. |
| **Heap & aliasing** | Arbitrary raw pointers via separation logic. | Owned values + indexed tables (`no addresses`) proved automatically; raw byte slabs modeled as byte arrays. Arbitrary raw pointer graphs are disallowed. |
| **Floats** | Bit-exact IEEE-754. | Bit-exact IEEE-754 in Core IR and binary lifter; fast-math forbidden unless proved within bounds in `alt`. |
| **Threads** | Full concurrent separation logic, including lock-free algorithms. | Structured `par`, `Chan`, and `Shared[T]` locks proved automatically via sequentialization + DPOR (`ask`). *Honest gap:* weak-memory lock-free atomics still need author-supplied rely-guarantee invariants (though SMT discharges obligations). |
| **Stack, memory, time, crash state** | None. | Static stack bounds (unguarded recursion banned in `prove`), `alloc` byte budgets, `fuel` step bounds, and crash consistency via ordinary `Disk` models. |
| **Foreign code (JS/C)** | Theorem collapses completely. | Conditional theorem preserved: explicit named boundary axioms (e.g., JS shape + `no_gc` immutability), runtime-checked on entry and differentially tested via `ask`. |
| **Trusted Computing Base (TCB)** | Proof kernel + x86-64 ISA model + OS/loader. | Lean kernel + x86-64/Arm64 ISA lifter + Core IR semantics (cross-checked against real binaries by `ask`) + OS/loader + explicit FFI axioms. **Not trusted:** Clang, SMT solvers, speculative vectorizer, frontend heuristics. |

---

#### 5. JavaScript interoperability (interpreted vs. AOT)

| Value | Interpreted JS caller | Whole-program AOT typed TS caller |
|---|---|---|
| **Call entry** | Generated C trampoline (~5–15 ns) enters `no_gc` window (GC/fuel-pause disabled while cage views exist). | Both emit C into the same Clang TU/LTO: direct C ABI call (~4 ns, or 0 ns inlined). |
| **Object (`Msg`)** | Single integer check `obj.shape == EXPECTED_SHAPE` (rules out getters, proxies, changed prototypes); fields read directly at fixed 32-bit slot offsets in-cage. Polymorphic shapes fall back to a 4-entry shape cache or rooted `js.get`. Zero copy on fast path. | Fixed-layout C struct with unboxed fields passed as `const Msg*` (`ref Msg`). Zero shape checks, zero copy. |
| **Array of objects (`[Msg]`)** | Check array shape (dense, no holes), read backing store pointer + length directly in-cage. Loop dereferences 32-bit cage offsets and checks element shape (hoisted when monomorphic). Zero copy. | Contiguous slice `(ptr, len)` of fixed-layout structs or unboxed slots passed directly as `[Msg]`. Zero shape checks, zero copy. |
| **String (`Str`)** | Check string header: **flat ASCII** (valid UTF-8) constructs a zero-copy 2-word `ref Str` pointing into the cage. **Latin-1 / UTF-16 / rope** lazily flattens/transcodes to UTF-8 into a thread-local scratch arena freed on return. | Same flat-ASCII zero-copy `ref Str` fast path (monomorphic string types skip rope checks); non-ASCII/UTF-16 transcodes to scratch arena. |
| **Number (`f64`/`usize`)** | Register arg: NaN-unbox (1–2 ops). Heap 32-bit slot: tag test → 29-bit int shifts right (1 op), or boxed double loads 8 bytes from cage offset. Double-store arrays load `f64` directly. | Plain unboxed `double` / `int64_t` in registers or struct fields. Zero tagging or boxing. |
| **Returned list (`List[Summary]`)** | Native work finishes and drops all input cage views, exits `no_gc`, then allocates the JS `Array` + `Summary` objects (pre-registered shape) in one inlined bump-pointer nursery batch (safe if GC runs; ASCII strings allocate as 1-byte JS strings, or pass-through JS string handles are reused). Large `@repr(slab)` returns write flat records into a pinned RC *slab* with zero per-object allocation. | Writes directly into the engine's typed backing store (or pinned slab) with unboxed fields—no NaN-boxing and no per-object headers when typed TS unboxes records. |

---

#### 6. The eight tensions

1. **Check removal vs. soundness:** Keep checks by default (using 64-lane speculative vectorization so loops still run at SIMD speed); drop a check *only* when binary translation validation certifies the check-free machine code in Lean.
2. **Never refuse working code vs. ship-time proofs:** `run`/`build` check only simple types, modes, and effects (~60 ms) and never demand proofs; `prove --strict` is a separate CI/shipping gate that verifies every required `law` and `alt`.
3. **High-level growing collections vs. low-level allocation control (no GC, no lifetimes):** Owned value collections (`List`, `Map`, `Str`) allocate via an ambient `alloc` capability and drop deterministically; low-level code enforces `pure`/`no_alloc` or binds `using alloc = arena` in one line.
4. **Graphs, caches, and engine heaps:** Cyclic/aliased structures use contiguous tables (`[Slot; N]`, `List[Node]`, or the JS cage) indexed by integer handles, preserving value semantics and O(1) cache locality without raw pointers.
5. **Source theorem + Clang optimizer + machine vectors:** Lower vectorization *above* Clang (via `alt @simd` or compiler-emitted explicit vector IR) and run Clang with loop auto-vectorization disabled (`-O2 -fno-vectorize`), so Clang still optimizes scalar/register/instruction scheduling while preserving 1-to-1 loop structure for binary validation.
6. **Threads:** Structured `par`, channels (`own T`), and `Shared[T]` locks inherit value/sequential proofs plus DPOR interleaving tests (`ask`); lock-free atomics use explicit `Atomic[T]` with rely-guarantee invariants discharged by SMT.
7. **Mutable, moving, untyped JS objects:** Borrowed JS values are second-class `ref` views valid only inside a `no_gc` capability window (so GC cannot move and JS cannot mutate them) after a shape check that rules out proxies/getters/holes; proofs hold conditionally on those named boundary axioms.
8. **Avoiding 154,000 lines:** One Core IR serves execution, testing, and proving; Clang does codegen; Lean's kernel checks certificates; one `assert`/`law` mechanism replaces 15 domain checkers.

---

#### 7. What we leave out and estimated tool size

**Left out:** macros, proc-macros, and executable build scripts; lifetime parameters and region inference; custom optimizing codegen/register allocator/linker (Clang handles codegen); our own proof assistant or tactic language; 15 separate domain-specific static analyses; 6-target binary lifters (only x86-64 and Arm64 initially; other targets run safely with checks kept); dependent typechecking in normal builds; OOP inheritance, exceptions, implicit numeric conversions, and arbitrary operator overloading. (We keep indentation for its 8% token win, relying on expression-typed blocks and `doubt` to catch the 0.6% silent tab-shift hazard.)

**Estimated tool size (~28,000–32,000 lines, 5 CLI commands: `run`, `build`, `ask`, `doubt`, `prove`):**
- Frontend (parser, simple types, mode/effect/borrow check → Core IR): ~6,000 lines.
- Backend (Core IR → C, speculative 64-lane vectorization, JS ABI emitter, per-fn build cache): ~5,000 lines.
- Falsification (`ask` Core IR interpreter + shrinker + DPOR + `doubt` mutator + `stops` BMC): ~4,500 lines.
- Prover & binary validator (Core IR → SMT/Lean terms + x86-64/Arm64 lifter + lockstep validator): ~10,500 lines.
- Runtime & stdlib (allocators, `List`/`Map`/`Str`, JS shape/nursery glue, `Chan`/`Shared`): ~4,000 lines.

---

#### 8. Weakest assumption and 1-day kill experiment

**Weakest assumption:** Compiling explicit-SIMD Core IR through Clang `-O2 -fno-vectorize` preserves enough loop/dataflow alignment for O-style automatic lockstep binary validation on both x86-64 and Arm64 *without* sacrificing SIMD performance. Clang frequently folds intrinsics, spills vector lanes, or unrolls/peels loops in ways that break automatic lockstep matching.

**1-day kill experiment:** Take 10 real kernels (W2 `scan_esc`, UTF-8 validation, CRC32, JSON structural scan, binary search, hash probe, `memchr`, base64, dot product, 16-element sort), emit explicit SIMD C intrinsics, compile with Clang `-O2 -fno-vectorize` on x86-64 and Arm64 (20 binaries), and run O's binary validator against the Core IR.
- **Kill numbers:** Kill the design if **fewer than 16/20 (80%) validate automatically** (or median validation exceeds **30 s/kernel**), **OR** if `-fno-vectorize` plus validator-friendly flags slows the 10 kernels by **>15% geomean** against unrestricted Clang `-O3`.

---

### Further Ideas

#### Idea 2: Checked Clang Default + Tiny Verified Micro-Emitter for `kernel`s Only

- **Central rule:** Never verify Clang's machine output. Compile ordinary code through Clang with runtime checks *always retained* (using R's 64-lane speculative vectorization for speed), and route only small `@kernel` functions (<100 lines, no heap, explicit SIMD/registers/instructions) through a tiny (~2,500-line) direct-to-machine-code emitter whose instructions are proved correct by construction.
- **Better than Idea 1:** Kills Idea 1's biggest risk (Clang breaking binary validation), cuts tool size to ~16,000–18,000 lines, and makes proofs fast and immune to Clang version upgrades.
- **Worse than Idea 1:** Drops full-program binary-level theorems (Property 4 vs. Rattle)—for non-kernel functions, Clang is trusted for functional correctness (though retained checks still bound safety), and check-heavy non-vectorizable code pays the ~8% (up to 19%) check tax.
- **Program showing the difference (W2):** `scan_esc` becomes a verified `@kernel` emitted directly to Arm64 bytes without Clang, while W1 (`summarize`) compiles via Clang with checks kept and source-level proofs only:
```
@kernel @arm64
pub pure fn scan_esc(b: [u8]) -> usize:
  var i: usize = 0
  while i + 16 <= b.len:
    let v = v16u8.load(b[i..i + 16])
    let m = (v < v16u8.splat(0x20)) | (v == v16u8.splat('"')) | (v == v16u8.splat('\\'))
    let nib = u64.from_bits(arm64.shrn8b(m, 4))
    if nib != 0: return i + usize(nib.ctz() >> 2)
    i += 16
  for j in i..b.len:
    if b[j] < 0x20 or b[j] == '"' or b[j] == '\\': return j
  return b.len
```

#### Idea 3: First-Class Regions (Bulk Arena Memory, No Per-Value Free)

- **Central rule:** Remove general heap allocation and per-value destructors entirely; every dynamic object lives inside an explicit lexical `Region` value (an arena/slab), pointers are typed region offsets (`Ptr[R, T]`), and freeing happens only by dropping or resetting a whole `Region` in O(1).
- **Better than Idea 1:** Cyclic graphs, ASTs, and JS-style heaps work directly with typed pointers (no manual slot tables); memory caps reduce to one integer (`r.used <= LIMIT`); returning an entire graph or `List[Summary]` to JS becomes an O(1) pinned-slab handoff with zero copying.
- **Worse than Idea 1:** High-level code (W1) must thread regions manually, and long-lived caches with individual evictions (W5) either fragment until compaction (causing latency cliffs) or force manual free-lists inside a region, breaking the simplicity.
- **Program showing the difference (W5):** Evicting individual variable-sized images can no longer free one buffer; the cache must periodically copy live images between two alternating regions:
```
pub type Cache:
  active: Region
  reserve: Region
  max_bytes: usize
  entries: List[Ptr[active, Entry]]

fn compact(mut c: Cache):
  c.reserve.reset()
  for e in c.entries:
    e.img = c.reserve.clone(e.img) // stop-the-world copy to reclaim evicted bytes
  swap(mut c.active, mut c.reserve)
```

---

### Confidence and Risk

- **Confidence that the best idea achieves all six properties:** **65 / 100.** Properties 1, 2, 3, and 5 follow almost directly from what O, R, and K already measured (~85–90%), and Property 6 aligns tightly with the engine's existing cage/shape/AOT design (~75–80%); the discount comes from full-strength automatic verification across optimized SIMD binaries and lock-free concurrency.
- **Property most likely to fail:** **Property 4 (Verifiable as well as Rattle or better, for much less effort)**—specifically at the collision of Clang-compiled vectorized machine code and weak-memory lock-free threads. If that breaks in the 1-day experiment, drop whole-program Clang validation and adopt Idea 2's verified micro-emitter for hot kernels.
