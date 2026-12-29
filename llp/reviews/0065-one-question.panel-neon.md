# LLP 0065 panel answer — Neon

**Reviewer:** Neon (`google/gemini-4-neon` through OpenRouter), max reasoning effort, a new session in an empty folder
**Date:** 2026-12-22, 03:15 to 03:24 local time
**Redactions:** In the answer, the name of a private project reads [our SQL database] in three places, since 2026-12-22. The hash below is that of the answer as it came. In what was sent, personal names, link targets to local files and the "Related" and "Author" lines were removed, and so were LLP 0064's Review and Replay sections.
**Method:** One pass. Every seat got the same message and saw no other seat's answer. It had the attachments below and no access to the repository.
**Outcome:** Three ideas. It would try the first, a one-page language with one oracle for traces, 70 out of 100. [LLP 0065](../0065-one-question.rfc.md#the-ideas-and-what-became-of-them) says what became of each. This answer does not accept the Draft.
**SHA-256 of the answer:** `c82b45307b67311a2a3de4877d1733340c52e76e4986cc30dd01a273351b7717`

What was sent, SHA-256

- The request · `65e045bef28d9357013b924a402f06903f801211302938d8ddb39eab40a8d116`
- The request and its four attachments, as one message of 20,247 words · `61a32198e5a48d2a351cc419fc964728fd0e8facc0b24574f749ac8e3f6f15cc`

The attachments were LLP 0063, LLP 0064, P's short guide with its chapters on
machine control, crash trials and order files, and programs. The programs were
`apply.rs`, `locked.rs`, `locked_bits.rs` and `locked_fast.rs` from
`examples/q/tour/`, and from the SQL database written in P its commit path,
the order file and crash trial of that, and its values.

**Two statements in the request are wrong.** The warm reopening that showed a
transaction which was gone after a cold one was caught in a design. It never got
into a program. And the log record that was taken for a torn one was a damaged
record, not a good one.

The request, in full

> You are one member of a small panel. Do not spawn agents, clone anything, run remote
> commands or edit files. Everything you need is in this message, so do not look for
> other files. Another member gets exactly this message. You will not see each other's
> answers.
>
> # What we want from you
>
> **Your best idea for a much simpler design that does everything, or nearly everything,
> that two experiments called P and Q are for.**
>
> We build an experimental systems language and its tools. AI agents write most of the
> code in it. P and Q are two attempts. Each works in part, and together they have become
> too much: too many concepts, commands, checkers and lines. We do not want a merger of
> the two with a new name. We want to know what you would build if you had learned
> everything they taught and could start again with one page.
>
> If you have two or three ideas that really differ, give them all, best first. We can
> try more than one. One strong idea is better than three weak ones.
>
> You are free to propose a smaller language, no language, only a tool, a library in a
> language that exists, another model of what a program is, or something we have not
> thought of. If you break one of the decisions listed below, say which and why it is
> worth it.
>
> # What P and Q are for
>
> Number these in your answer. "Nearly everything" means you may give some up. Say which.
>
> 1. **Writing.** An agent writes and changes code at least as fast as in Rust. A program
>    that works is never refused.
> 2. **Memory.** Safe. Layout and allocation are visible and chosen by the author. Records,
>    tagged unions, signed numbers, slices.
> 3. **Edits.** After an edit, say whether any caller can get a different answer, and show
>    an input that proves it.
> 4. **Tuning.** A fast version stands on a plain one. What is known of the plain one holds
>    for the fast one.
> 5. **Rules.** State a rule and know that it holds for every input. When somebody wants it,
>    the guarantee is as strong as a machine-checked theorem, for less effort than writing
>    the proof.
> 6. **Stops.** Say whether any input can make the program stop.
> 7. **The outside.** The order of writes and syncs, a reply that says "it may have
>    happened", recovery after a crash, several requests in flight.
> 8. **Pieces.** Code that stops when its output is full and goes on later. Live state that
>    moves to a new version of the code.
> 9. **The machine.** Control down to one register or one instruction where an author wants
>    it, and a check on the code that was really linked.
> 10. **Speed of work.** From a saved edit to a run in about 100 ms. Proof never delays a run.
>     Builds faster than Rust's, with little disk.
> 11. **Neighbors.** Works with TypeScript on the same memory, and through the C ABI.
> 12. **Cost.** Promises such as "reads at most 16 bytes past its answer", and a warning
>     when something gets 50 times slower.
> 13. **Parts.** What a caller relies on survives a change inside what it calls.
>
> Beyond these: beat optimized Rust at run time. The programs we care about are a layout
> engine, a JavaScript engine, a database and an operating system.
>
> # How big they are now
>
> **P** is a language with its own compiler and checkers.
>
> - An author meets typed records and enums, loans (`read`, `edit`), slices, `split`, `scope`,
>   `reserve` and `drop`, four kinds of loop, and about a dozen kinds of clause and directive:
>   `needs`, `gives`, `clean`, `keep`, `down`, `assert`, `each`, `auto`, `validate`, `scan`,
>   `unroll`, `spread`, order files, caller laws, and `//%` lines for instructions.
> - 32 top-level commands. Three of them have 19 subcommands between them.
> - At least fifteen separate checkers and comparers: one for source obligations, one for
>   scanners, one for 256 byte values, one for byte pairs, one for scalar functions, one for
>   histories of calls, one for derived writers, one for resumable writers, one for policy
>   decisions, one for file modules, one for the order of effects, one for callers, one for
>   crashes, one for linked machine code, and one that runs two versions side by side.
> - About 154,000 lines of tool, test and experiment code. 54,000 are for machine control. The
>   checker for source obligations is 10,900 lines of Rust. Three of its semantics (the
>   interpreter, the C it emits, and the machine model) have no theorem that joins them.
> - One real application, a small SQL database of about 5,000 lines, with about 200 proof
>   clauses.
>
> **Q** is a design and a prototype.
>
> - It asks two questions about ordinary code. *Does every caller still get the same answer?*
>   *Can any input make this stop?* The replies are `same`, `differs` with an input, and `open`.
> - It runs both versions first. If no run shows a difference it guesses from the runs what
>   stays true and lets a solver try to break each guess with one arbitrary turn of the loop.
> - The prototype is 9,000 lines of Python with two readers, four proof strategies and a
>   solver. A separate tool that only runs two versions is 2,700 lines. More than forty wrong
>   `same`s have been found and fixed. Most came from misreading the program.
>
> # What we have learned
>
> The two attached documents have the detail. In short:
>
> - **Checkers refused right programs.** All 26 refusals that could be traced were of programs
>   that worked. That was the whole gap to Rust in one blind trial.
> - **Checkers passed wrong programs.** One wrong program met all 71 of its proof goals. Safety
>   is not the answer.
> - **A second version of the answer caught them**: an example, the old version, a plain rule,
>   a simulated disk.
> - **New notation has tied Rust at best.** The two trials that beat Rust did so because the
>   author wrote less program: only the rules, or a call to a generator. 26 s against 45 s,
>   and 16 s against 20 s.
> - **Runs found nearly every planted wrong change** when they were compiled and aimed. No proof
>   has yet found a mistake in real work that runs had missed. What a proof adds is `same` for
>   every input, so that somebody may rely on it without looking.
> - **Agents do not get plain rewrites wrong.** This is new, nobody has reviewed it, and the
>   documents below were written before it. We collected 210 real edits by agents that were
>   meant to change nothing, from 78 commands and commits. **None was wrong** (95% limit: 1.7% of
>   the edits, 4.6% of the commands). Q's prover showed 84 of them (40%) to be the same for every
>   input and could not read 67. At least 31 of the 210 were made only to satisfy P's checker. It
>   is four days of strong agents, mostly on one database.
> - **The mistakes that did get into programs were about the outside and about state that lasts.**
>   Reviewers from other model families found seven: a last sync shared by two steps of recovery
>   (P's checker and its crash trial both passed it), an acknowledged commit lost after a sync that
>   failed, freed pages that were not wiped, a cached page mask that was trusted, two roots inside
>   one 16 KiB page of the disk, a good log record taken for a torn one, and a warm reopening that
>   showed a transaction which was gone after a cold one. The agents' own tests or models found
>   three: a cancellation that left a lock held, a fall back to an old state on a weaker simulated
>   disk, and a shortcut in a JavaScript engine that changed `RegExp.$1`. P's checker found one, a
>   missing check for room.
> - **Speed came from the algorithm and the layout.** Rust got the same gains from the same
>   changes.
> - **After an edit people wait for linking and loading**, not for checking. Checking a small
>   edit takes 1 to 7 ms, and running it from a new image 100 to 400 ms.
> - **With effects, what may happen next is part of the answer.** A write that may have
>   happened is not a write that failed.
> - **Each new application grew its own checker.** The better ones share a shape: the author
>   says what to compare and the tool owns the search.
> - **Most wrong proofs came from reading the program wrongly**, not from the proof.
>
> # Decisions so far
>
> - Nothing in production changes. These are experiments.
> - Q is to start from P's language and not from Rust. The reason is that Rust's data types,
>   names and generics made programs hard to read for a prover, and that this project exists to
>   replace Rust. You may argue against it.
> - Not wanted: a tracing garbage collector, lifetime parameters as in Rust, macros or build
>   scripts that run arbitrary code, a new general compiler backend while C through Clang
>   will do.
> - People here review tests, rules and reports. They do not review code.
>
> # Five tasks
>
> Use these to show your design. We will try the ideas on the same five.
>
> **T1. Settings.** Apply a batch of edits to eight slots, all or none. The top byte of an edit
> is a slot, the rest its value. If any slot is out of range change nothing and return the
> position of the first bad edit, counting from one. Otherwise return 0. The change: a slot that
> holds zero is locked, and an edit to it is bad. An edit earlier in the same batch can lock a
> slot. Two mistakes that were really made: writing straight into the slots, and checking all
> the locks before the first write.
>
> **T2. Line feeds in pieces.** Write the position of every line feed of a text into an array
> that the caller lends. The text arrives in pieces and the array may be full, or have no room
> at all. The next call goes on. The mistake that was really made: a position that was owed when
> the array was full got lost or paid twice, which shows on the third or fourth call.
>
> **T3. Commit.** A database keeps pages, two root slots and an epoch. To commit it writes the
> changed pages to unused places, syncs, writes the root for the next epoch into the older slot,
> and syncs. Every call can fail, succeed in part, or fail after it did its work. The machine
> can lose power anywhere, and then any part of what was not synced may be on the disk. After a
> restart the database must show the last state it acknowledged or the one it was writing.
> P's version is in attachment 4.
>
> **T4. Sum by hand.** `total = total + x[i] * factor + bias` over 32-bit words, wrapping. One
> author wants to choose the instruction for the middle, another wants the total in one register,
> a third wants four at a time with a tail.
>
> **T5. Values.** Arithmetic and comparison of SQL values: null, 64-bit integers that must not
> overflow, and texts up to 23 bytes. P's version is in attachment 4. The mistake that was
> really made: false AND null came out as null.
>
> # How to answer
>
> Under 3,500 words in all. For each idea:
>
> 1. **The idea in two sentences**, and the insight that makes it simpler.
> 2. **Everything an author has to know**, as a list. Then what the tool has to contain, and
>    what has to be trusted.
> 3. **T1 with its change, and T3, written out** as an author would write them, and what the
>    tool answers. A line or two for each of T2, T4 and T5.
> 4. **The thirteen points**: how each is met, by number, or that it is given up.
> 5. **What goes away** from P and from Q.
> 6. **The weakest assumption**, and the smallest experiment that could kill the idea within a
>    day, with the number that would kill it.
>
> Then finish with two short answers. Which of your ideas would you try first, and how sure are
> you, from 0 to 100, that it is a real simplification and not the same work somewhere else?
> What is the most tempting simple design that you rejected, and why?
>
> Skip praise and introductions. If you are unsure of something, say so.

The unabridged answer follows.

---

## Idea 1: One-Page Effect-Explicit Core + Single-IR Trace Oracle

### 1. The idea and insight

Replace P with a one-page, refusal-free systems language lowered to **one** flat typed SSA IR (~20 ops) that compiles straight to headerless C via Clang, and replace P’s 15 checkers and Q’s source reader with **one** Trace Oracle operating solely on that IR and its linked binary. Every verification task—edits, tuning, laws, traps, streaming, crashes, costs, and machine code—becomes one question: *do two state machines emit the same observable trace?*

**Insight:** Your data shows agents almost never botch plain rewrites (0/210), compile-time proof refusals hurt only right programs (26/26), and 9/10 real bugs lived in persistence, recovery, and edge-case specs. Putting **adversarial deterministic simulation + compiled diff-fuzzing** first on one canonical IR catches the bugs that actually happen, while making **certificate-checked proof** an opt-in, non-blocking upgrade on the exact same IR—eliminating Q’s misreading bugs and P’s three unjoined semantics.

### 2. Author surface, tool contents, and trusted base

**Everything an author has to know:**
- **Types & layout:** `bool`, `u8..u64`, `i8..i64`, `usize`, fixed-layout C-ABI `struct`/`enum`, fixed arrays `T[N]`, slices `T[]`, portable SIMD (`u32x4`, `u8x16`). No GC, no lifetime parameters, no macros, no generics.
- **Memory & safety:** Stack values, caller-supplied arenas/slices, and two non-escaping parameter modes: `read` (shared) and `edit` (exclusive, split via `split`). Bounds and `+ - * /` check and trap at runtime (`+% -% *%` wrap). Type-valid programs are never refused.
- **Control:** `if`, `match`, `loop`/`for`, `try` (`?`). No proof clauses (`needs`, `gives`, `keep`, `down`, `auto`, `spread`, etc.).
- **One effect mechanism (`port` & `yield`):** External I/O goes through typed `port` interfaces whose replies are `Done(v) | Refused(e) | Unsure(probe)` (`Unsure` is must-use/linear). Pausable functions use `yield`, compiling mechanically to a flat `struct` state machine.
- **Machine escape hatch:** Inline `asm` / register pins inside a `fast` function, checked against a `plain` twin.
- **Four file conventions & two commands (`run`, `check`):** `src/` (ships), `plain/` (reference), `laws/` (boolean functions + ghost counters like `max_read`), inline `//?` examples.

**What the tool contains (~15–20k lines total):**
1. **Frontend (~2.5k):** Parses to one ~20-op typed SSA IR; lowers `yield` to flat state structs; emits headerless C + `.h`/`.ts` layout bindings.
2. **Fast runner (~1k):** Per-module `clang -O0 -shared -fuse-ld=lld` hot-loaded into a persistent worker (`~60–90 ms` edit-to-run); `clang -O3 -flto` for release.
3. **Trace Oracle Layer 1 (~4k):** Coverage-guided compiled differential fuzzer + **Deterministic Simulation Testing (DST)** library with standard adversarial device models (reorder unsynced writes, 512B/4KB/16KB tear units, `Unsure` = both outcomes, failed-sync dirty cache, warm-vs-cold reopen, crash-during-recovery, cancellation, chunk cuts) + cost/op-count ratio checks.
4. **Trace Oracle Layer 2 (~6k, background/opt-in):** Untrusted invariant-guesser + CHC/SMT solver (Z3/CaDiCaL) on the single SSA IR emitting proof certificates; a **tiny independent Proof Checker (~1k)** verifying entry/step/exit + SAT/SMT proofs; a **Binary Validator (~2k)** that tests linked symbol bytes directly and lifts hot kernels via **Sail** ISA specs (ARM64/RISC-V complete; x86-64 partial—I am unsure how much manual x86 SIMD semantics would still be needed) into the same SSA IR.

**What is trusted:** For runs/fuzzing: Clang + host OS. For machine-checked proofs: the ~20-op SSA semantics, the ~1k Proof Checker (and DRAT/Alethe verifier), and for linked machine proofs the Sail ISA spec (NOT Clang, NOT the linker, NOT the invariant searcher, NOT the solver).

### 3. The five tasks

**T1 (Settings, with lock change):**
```text
// plain/settings.c1
fn apply(read edits: u32[], edit slots: u32[8]) -> usize {
    let mut next = slots
    for i in 0..edits.len {
        let s = edits[i] >> 24
        if s >= 8 || next[s] == 0 { return i + 1 }
        next[s] = edits[i] & 0x00ff_ffff
    }
    slots = next
    return 0
}

// laws/settings.c1
law refused_clean(read edits: u32[], read slots: u32[8]) -> bool {
    let mut after = slots
    apply(edits, edit after) == 0 || after == slots
}

// src/settings.c1 (fast bitmask version)
fn apply(read edits: u32[], edit slots: u32[8]) -> usize {
    let mut locked: u8 = 0
    for k in 0..8 { if slots[k] == 0 { locked |= 1 << k } }
    for i in 0..edits.len {
        let s = edits[i] >> 24
        if s >= 8 || ((locked >> s) & 1) != 0 { return i + 1 }
        if (edits[i] & 0x00ff_ffff) == 0 { locked |= 1 << s }
    }
    for i in 0..edits.len {
        slots[edits[i] >> 24] = edits[i] & 0x00ff_ffff
    }
    return 0
}
```
*Tool answers:*
- In-place buggy version: `differs (12 ms): edits=[0, 0x08000000], slots=[1,0..] | plain: 2 unchanged | src: 2 slots[0]=0; law refused_clean FAILS`.
- Lock-before-write buggy version: `differs (14 ms): edits=[0, 0], slots=[1,0..] | plain: 2 unchanged | src: 0 slots[0]=0`.
- Bitmask version: `runs: 0 diffs in 100k cases (1.4x faster); bg-proof: proved same (8-bit slot summary invariant) + never traps + inherits refused_clean`.

**T3 (Commit):**
```text
// src/commit.c1
port Disk {
    write_batch(read ops: WriteOp[]) -> Reply<u32>   // Done | Refused | Unsure(Probe)
    sync() -> Reply<u32>
    read_at(off: u64, edit dst: u8[4096]) -> Reply<u32>
}

struct Db { epoch: u64, frozen: bool, dirty: u32[64], ndirty: u32 }

fn root_off(epoch: u64) -> u64 { ((epoch & 1) as u64) * 16384 } // >=16KiB apart

fn commit(edit db: Db, read pool: u8[], port disk: Disk) -> Reply<u64> {
    if db.frozen { return Refused(ERR_NEED_REOPEN) }
    let ops = build_private_bank_writes(db, pool)
    match disk.write_batch(ops) { Done(_) => {} _ => return Refused(ERR_IO) }
    match disk.sync()           { Done(_) => {} _ => return Refused(ERR_IO) }

    let next = db.epoch + 1
    let root = pack_root(db, next) // magic, epoch, map hashes, crc64
    let r_op = [WriteOp { off: root_off(next), data: root }]
    match disk.write_batch(r_op) {
        Refused(e) => return Refused(e),
        Unsure(p)  => { db.frozen = true; return Unsure(p) }
        Done(_)    => {}
    }
    match disk.sync() {
        Done(_) => { db.epoch = next; db.ndirty = 0; return Done(next) }
        Refused(_) | Unsure(_) => { db.frozen = true; return Unsure(probe_root(next)) }
    }
}

// laws/commit.c1 — runs standard adversarial Disk suite (512B/4KB/16KB tear,
// reorder, failed-sync dirty cache, Unsure branches, warm==cold, mid-recovery crash)
law crash_durable(trace: OpSeq) -> bool {
    sim::durable_step(commit, open_and_sync_winner, trace, DiskModel::ALL)
}
```
*Tool answers:* If `root_off` uses `8192` instead of `16384`: `FAILS (0.4 s) under DiskModel::Tear16K: root write at 8192 tore slot 0 on crash; cold_open found neither epoch 1 nor 2`. If `commit` returns `Refused` when root `sync()` fails: `FAILS (0.2 s): commit returned Refused, cold_open recovered epoch 2`. With the code above: `PASSES 250k fault schedules (1.8 s), 0 warm/cold divergences, 0 mid-recovery regressions; unbounded proof: open (external device)`.

- **T2 (Line feeds in pieces):** Author writes a 5-line loop calling `yield pos`; compiler lowers it to a flat `struct` state machine (no lost/double-paid offsets). A hand-tuned SIMD version is checked by comparing chunked calls (including room=0 and 4+ calls) against the `yield` version.
- **T4 (Sum by hand):** Plain 1-line wrapping loop; fast twin uses `u32x4`+tail or inline `asm("madd ...")` with register pin `w8`. Binary Validator diff-runs linked bytes against `plain` and proves equivalence via Sail+SMT.
- **T5 (Values):** Explicit 32-byte `enum Value { Null, Int(i64), Text(len: u8, data: u8[23]) }`, checked `i64` ops via `try`, plain 3-valued `and`/`or` truth-table law; diff-fuzzing + SMT proves the finite truth table and catches `false AND null => null` in <50 ms.

### 4. The thirteen points

1. **Writing:** No proof refusals, 1-page syntax, instant runtime feedback; agents match or beat Rust speed.
2. **Memory:** Safe via runtime checks + non-escaping `read`/`edit` loans + explicit-layout structs/enums/slices/signed ints; zero GC or lifetimes.
3. **Edits:** Layer 1 diff-fuzzes changed functions against `main` in ~50 ms with shrunk counterexamples; Layer 2 upgrades to `proved same` in background.
4. **Tuning:** `src/` verified against `plain/`; proved `same` inherits all laws and `never`-trap verdicts.
5. **Rules:** `law` functions checked by fuzzing first, then certificate-checked SMT/CHC proof on the ~20-op IR when requested (machine-checked strength without writing proofs).
6. **Stops:** Every trap is an explicit SSA op; Layer 1 fuzzes for traps, Layer 2 proves `never` (not termination—explicitly given up for general loops).
7. **The outside:** Explicit `port`s, linear `Unsure`, batched writes, and standard adversarial DST suite catching all 7 real persistence/recovery bug classes.
8. **Pieces:** `yield` compiles to flat state structs; live migration is a plain `migrate(V1)->V2` function checked by trace equivalence.
9. **The machine:** Portable SIMD + inline `asm`/register pins; linked binary bytes validated directly against `plain` (diff-run + Sail-to-SMT).
10. **Speed of work:** Per-module Clang `-O0` + `lld` hot-load hits ~60–90 ms with minimal disk; proofs run asynchronously.
11. **Neighbors:** Pointer-free C-ABI structs/buffers + compiler-emitted `.h` and `.ts` `TypedArray`/`DataView` wrappers share memory zero-copy.
12. **Cost:** Ghost counters (`max_read`) turn lookahead bounds into ordinary `law`s; diff-runner flags slowdowns (>5x–50x) on scaled inputs automatically.
13. **Parts:** Verdicts hash resolved boundary IR; `same` callee edits preserve all caller verdicts; private helper diffs are suppressed if outer boundary is `same`.
- **Beat Rust:** Achieved via data-oriented pointer-free layouts, safe check elision where `never` is proved, portable SIMD, and oracle-guarded `asm` tuning.

### 5. What goes away

**From P:** All 15 bespoke checkers, 30 of 32 commands, all proof clauses (`needs`/`gives`/`clean`/`keep`/`down`/`auto`/`unroll`/`spread`), 3 of 4 loop forms, the 10.9k static-obligation checker, the 54k custom multi-arch backend/scheduler, order/caller policy files, and Pilot interpreter.
**From Q:** Both source/MIR text readers (and their 40+ misreading bugs), and treating plain refactoring proofs as the primary bug-finder.

### 6. Weakest assumption & 1-day kill experiment

**Weakest assumption:** A tiny language without generics/traits won't creep back into P's size when writing a JS engine and OS, and per-module Clang `-O0` + Sail lifting stays fast and simple.
**1-day kill experiment:** Build a 600-line prototype (SSA IR -> headerless C -> `clang -O0 -shared -fuse-ld=lld` hot-loader + adversarial Disk DST) and run it on T1, T3, T5, and [our SQL database]'s 7 re-planted real persistence bugs.
**Kill numbers:** Kill if median edit-to-run exceeds **150 ms** on a 5k-line module, OR the standard Disk DST misses **>= 1** of the 7 re-planted real bugs, OR **>= 1** wrong `proved` verdict escapes 500 seeded mutants.

---

## Idea 2: No New Language — "Flat Rust" Profile + Compiler-Native Oracle

### 1. The idea and insight

Abandon building a new language; write in **Flat Rust** (a mechanically linted `#![no_std]` subset: flat `#[repr(C)]` structs/enums, slices, arenas/indices, no explicit lifetimes, no macros, no `build.rs`), and build **one** external Oracle tool hooking directly into `rustc` (`rustc_public`/Kani/LLVM-IR) plus a Deterministic Simulation Testing crate.

**Insight:** Breaks the "replace Rust / start from P" decision—justified because P already converged halfway to Rust (`struct`/`enum`/`match`/`i64`/slices), new notation never beat Rust in any trial, agents already know Rust cold, and Q failed to read Rust (60/2,661) because of *workspace data types* (`&str`, `Box`, trees, macros), not Rust syntax. Constraining the *coding profile* instead of inventing a compiler deletes 100% of frontend/semantics maintenance and misreading bugs.

### 2. Author surface, tool contents, and trusted base

**Everything an author has to know:**
- Standard Rust, minus 5 lint-forbidden items: explicit lifetime parameters (`'a`), proc/declarative macros, `build.rs`, `std` heap graphs (`Box`/`Rc`/`String`), and `unsafe` outside isolated `fast` kernels.
- Conventions: `plain` module, `laws` tests, `Port` traits for all I/O/allocation with `#[must_use] enum Reply<T> { Done(T), Refused(Err), Unsure(Probe) }`.
- Two commands: `oracle run` (Cranelift fast build + diff-fuzz + DST) and `oracle prove` (background Kani + StableMIR inductive prover + binary check).

**What the tool contains (~8–10k lines total):**
1. **Flat-Rust lint & build driver (~1k):** Enforces the profile via `rustc` lints; invokes `rustc -Zcodegen-backend=cranelift` directly (bypassing Cargo/proc-macro bloat) for fast dev runs, LLVM `-O3 -flto` for release.
2. **Diff-fuzzer & Adversarial DST crate (~3k):** Same compiled differential runner + adversarial Disk/Cancel/Chunk simulator as Idea 1, using ordinary Rust traits.
3. **Compiler-Native Prover (~4k):** Generates Kani harnesses automatically for bounded equivalence/laws/no-panic; runs Q’s single-step inductive prover directly on `rustc_public` (resolved StableMIR—zero text parsing!) for unbounded proofs, checking final invariants with a small checker.
4. **Linked-Binary Validator (~2k):** Diff-runs linked `asm!` symbols against `plain` and optionally validates via Alive2 (LLVM IR) or Sail (machine bytes).

**What is trusted:** `rustc` (type/borrow checker, StableMIR, LLVM), Kani/CBMC or SAT/SMT proof checker, and Sail (for `asm!`). Zero custom frontend semantics.

### 3. The five tasks

**T1 (Settings, with lock change):** Uses the exact Rust listings from Attachment 4 (`plain::apply` and `src::apply` with `locked: u32` bitmask, plus `laws::refused_changes_nothing`).
*Tool answers:* Diff-fuzzer catches both buggy versions in <50 ms with `[0, 0x8000000]` and `[0, 0]`. For the bitmask version, Kani settles `same` and `no-panic` up to `len <= 16` in ~1.2 s; the StableMIR inductive prover upgrades to unbounded `same` (or reports `bounded(16) proved; unbounded open`).

**T3 (Commit):**
```rust
pub trait Disk {
    fn write_batch(&mut self, ops: &[WriteOp]) -> Reply<()>;
    fn sync(&mut self) -> Reply<()>;
    fn read_at(&mut self, off: u64, dst: &mut [u8; 4096]) -> Reply<()>;
}

pub fn commit<D: Disk>(db: &mut Db, pool: &[u8], disk: &mut D) -> Reply<u64> {
    if db.frozen { return Reply::Refused(Err::NeedReopen); }
    let ops = db.dirty_bank_ops(pool);
    if !disk.write_batch(&ops).is_done() { return Reply::Refused(Err::Io); }
    if !disk.sync().is_done()            { return Reply::Refused(Err::Io); }

    let next = db.epoch + 1;
    let root = db.pack_root(next);
    let r_op = [WriteOp { off: ((next & 1) * 16384), data: &root }];
    match disk.write_batch(&r_op) {
        Reply::Refused(e) => return Reply::Refused(e),
        Reply::Unsure(p)  => { db.frozen = true; return Reply::Unsure(p); }
        Reply::Done(())   => {}
    }
    match disk.sync() {
        Reply::Done(()) => { db.epoch = next; db.clear_dirty(); Reply::Done(next) }
        _               => { db.frozen = true; Reply::Unsure(Probe::Root(next)) }
    }
}
```
*Tool answers:* Same adversarial `DiskModel::ALL` DST crate as Idea 1—runs natively at ~200k fault schedules/sec, catching 16 KiB root-slot tearing, failed-sync dirty caches, warm-vs-cold divergence, and mid-recovery crashes with minimal shrunk traces.

- **T2 (Line feeds in pieces):** Explicit `#[repr(C)] struct ScanState` (or nightly Rust `gen` coroutine) checked against a whole-buffer `plain` function via chunk-split diff-fuzzing (including room=0, 4+ calls) and Kani.
- **T4 (Sum by hand):** Safe `plain` loop vs `unsafe` `fast` twin using `core::arch::asm!` (`madd`, `inout("w8") total`) or SIMD intrinsics; verified by linked-symbol diff-fuzzing + Alive2/Sail.
- **T5 (Values):** `#[repr(C)] enum Value`, `checked_add`/`checked_mul`; Kani proves the entire SQL 3-valued truth table exhaustively in <1 s and catches `false AND null => null`.

### 4. The thirteen points

1. **Writing:** Exact Rust speed (agents' strongest language); borrow checker rarely fires on Flat Rust, though strictly speaking *can* still refuse valid code (minor weakening).
2. **Memory:** Full Rust safety + `#[repr(C)]` explicit layout + flat arenas; zero GC or explicit lifetimes.
3. **Edits:** Compiled diff-fuzzing (<100 ms after build) + Kani bounded + StableMIR unbounded equivalence.
4. **Tuning:** `src` vs `plain` with law inheritance; unsafe `asm!`/SIMD isolated to `fast` twins.
5. **Rules:** Laws checked by fuzzing + Kani (bounded exact) + StableMIR certificate prover (unbounded where decidable; slightly weaker reach than Idea 1’s 20-op IR because Rust MIR is richer).
6. **Stops:** Overflow checks kept on in release (`overflow-checks = true`); Kani/StableMIR checks for panics. Termination given up.
7. **The outside:** `Port` traits + `#[must_use]` `Unsure` + adversarial DST crate (identical strength to Idea 1).
8. **Pieces:** Flat `#[repr(C)]` state structs + chunk-split oracle + `migrate(V1)->V2` trace check; manual state machines unless Rust `gen` stabilizes (weaker authoring ergonomics than Idea 1's `yield`).
9. **The machine:** `core::arch::asm!` + intrinsics; linked binary checked via diff-run + Sail/Alive2.
10. **Speed of work:** **Partially weakened.** Direct `rustc -Zcodegen-backend=cranelift` on `#![no_std]` crates hits ~150–300 ms and ~50–150 MB disk—much better than Cargo Rust, but likely misses 100 ms without dylib hot-patching.
11. **Neighbors:** `#[repr(C)]` + `cbindgen`/TS-binding emitter shares flat buffers zero-copy with TypeScript and C.
12. **Cost:** Instrumented slice wrapper tracks `max_read` in tests/Kani; diff-runner alerts on >5x–50x regressions.
13. **Parts:** Same boundary-hashed verdict caching on resolved StableMIR.
- **Beat Rust:** Ties baseline Rust immediately, then beats idiomatic Rust by making aggressive layout/SIMD/`asm!` tuning cheap and oracle-checked.

### 5. What goes away

**From P:** Everything—all 154,000 lines, language, compiler, checkers, commands, and guides.
**From Q:** Both source/text MIR readers and the P frontend dependency; only Q’s core 1-step inductive prover survives, rewritten cleanly on `rustc_public`.

### 6. Weakest assumption & 1-day kill experiment

**Weakest assumption:** Flat Rust lifts compiler-IR/Kani readability from Q’s 2% to >85%, and direct Cranelift `rustc` is fast enough for agent iteration despite Rust’s compiler weight and nightly `rustc_public` churn.
**1-day kill experiment:** Port 30 representative [our SQL database] functions (including T1, T3, T5) to `#![no_std]` Flat Rust; measure warm edit-to-run with direct `rustc -Zcodegen-backend=cranelift` + Kani + DST.
**Kill numbers:** Kill if warm edit-to-run exceeds **300 ms** or build artifacts exceed **500 MB**, OR Kani/StableMIR fails to read or times out (>10 s) on **>25%** of the 30 functions.

---

## Idea 3: Executable Spec + Sound-by-Construction Schedules

### 1. The idea and insight

Change what a program is: authors write a **short, plain executable specification** (always runnable, zero tuning complexity) plus an optional **schedule** of composable, once-proved transformations (layout packing, chunking/resumption, copy-elimination, vectorization, instruction/register choice) that derive the fast C/asm implementation by construction—reserving adversarial DST for physical protocol refinements like disk commit.

**Insight:** Post-hoc equivalence proving between arbitrary imperative loops is undecidable (leaving T1's bitmask and loop-fusion `open`), and the *only* two trials where P beat Rust (26s vs 45s, 16s vs 20s) were when authors wrote rules/generators instead of tuned loops. Proving ~25 general rewrite rules **once** in Lean4 eliminates per-edit SMT search and turns tuning from "rewrite and pray the prover agrees" into "compose checked transformations."

### 2. Author surface, tool contents, and trusted base

**Everything an author has to know:**
- **Spec language:** The tiny refusal-free core from Idea 1 (plain structs, enums, slices, loops, `port`s)—written purely for clarity, never hand-optimized.
- **Schedule catalog (~20–25 directives):** Attached beside a function (e.g., `@no_copy`, `@bitmask_guard`, `@stream`, `@layout`, `@vectorize`, `@inst`, `@pin_reg`). If a schedule’s static side-condition fails, the compiler explains why and still runs the plain spec.
- **Protocol specs:** For stateful I/O (T3), a logical spec + physical implementation checked by the same adversarial DST suite.

**What the tool contains (~15k lines):**
1. **Spec compiler + fast Clang runner (~3.5k):** Same as Idea 1.
2. **Verified Rewrite/Schedule Engine (~5k):** Applies ~25 sound transformations (with static dependence/disjointness checks), each proved once in Lean4 over the ~20-op IR semantics.
3. **Adversarial DST + Diff-Fuzzer (~4k):** For specs vs laws, dual-agent brief checks, and physical protocols (T3).
4. **Small Law Prover + Binary Constraint Checker (~2.5k):** Proves laws on the short, plain spec (far easier than proving tuned code!) and audits linked machine instructions/registers against the schedule.

**What is trusted:** The ~20-op IR semantics, the Lean4 proofs of the ~25 schedule rules, the tiny side-condition checker, and Clang (unless linked bytes are also Sail-checked).

### 3. The five tasks

**T1 (Settings, with lock change):**
```text
fn apply(read edits: u32[], edit slots: u32[8]) -> usize {
    let mut next = slots
    for i in 0..edits.len {
        let s = edits[i] >> 24
        if s >= 8 || next[s] == 0 { return i + 1 }
        next[s] = edits[i] & 0x00ff_ffff
    }
    slots = next
    return 0
}

@schedule(apply) { bitmask_guard(next[k] == 0, bits: u8); split_validate_write }
```
*Tool answers:* On original T1, `@schedule { split_validate_write }` succeeds (disjoint read/write sets) and emits the 2-loop code with a theorem in 3 ms. Adding `|| next[s] == 0` immediately prints: `schedule inapplicable: condition reads next[s] modified in loop (buggy 2-loop rejected); running plain spec`. Adding `bitmask_guard(next[k] == 0, bits: u8)` checks that `next[k]==0` is monotonic/self-contained per slot and **synthesizes** the exact bitmask 2-loop code—proved equivalent by construction in 4 ms.

**T3 (Commit):** Physical shadow-paging cannot be derived from an in-memory map by local schedules, so T3 is written identically to Idea 1 (`commit` over `port Disk` returning `Done | Refused | Unsure`) and verified by the same adversarial DST suite (`DiskModel::ALL`), plus an optional `@refines logical_db` mapping (`open(disk) == logical_state`).
*Tool answers:* Same as Idea 1 (catches 16 KiB root tearing, failed-sync dirty cache, warm/cold mismatch, and mid-recovery crashes in <2 s).

- **T2 (Line feeds in pieces):** 4-line whole-buffer spec emitting positions + `@schedule { stream(in_chunk, out_buf) }` automatically synthesizes the flat resumable state machine—zero lost/double-paid offsets possible.
- **T4 (Sum by hand):** 1-line scalar sum + `@schedule { vectorize(4, tail); rewrite(a *% b +% c => madd); pin(total, w8) }`; guaranteed equivalent by construction and linked-binary audited.
- **T5 (Values):** Plain 10-line SQL enum + 3-valued logic spec + `@schedule { layout(Value, 32B, inline_bytes(23)) }`; eliminates manual bit-shift packing while catching `false AND null` in a readable 3-line truth table.

### 4. The thirteen points

1. **Writing:** Fastest of all 3 ideas when schedules fit (author writes only plain specs, never refused).
2. **Memory:** Same safe explicit-layout core as Idea 1, plus checked `@layout` packing (AoS/SoA/bitpacking).
3. **Edits:** Diff-fuzzing on plain specs; schedule-only edits are proved `same` in milliseconds with zero solver search.
4. **Tuning:** Strongest guarantee of all 3—fast code *is* a verified derivation of the plain spec.
5. **Rules:** Laws are proved on short, plain specs (where solvers succeed far more often) and inherited automatically by every scheduled build.
6. **Stops:** Checked on the plain spec; schedules preserve trap-freedom. Termination given up.
7. **The outside:** Falls back to Idea 1’s `port` + adversarial DST (schedules don't solve crash protocols).
8. **Pieces:** `@stream` solves resumable code cleanly; live migration is a checked `migrate` transform on flat state.
9. **The machine:** `@inst` / `@pin_reg` / `@vectorize` emit constrained C/asm, audited on linked bytes (less flexible than arbitrary hand-written `asm` when a needed rule isn't in the catalog).
10. **Speed of work:** ~60–90 ms edit-to-run via Clang `-O0` + `lld`; schedule proofs take milliseconds.
11. **Neighbors:** Explicit `@layout` generates `.h` and `.ts` zero-copy bindings.
12. **Cost:** Same ghost `max_read` laws + automatic regression warnings.
13. **Parts:** Schedule changes inside a callee are provably invisible to callers by construction.
- **Beat Rust:** Strong on kernels/layouts/streaming (like Halide), uncertain on whole JS-engine/OS algorithmic architectures outside the schedule catalog.

### 5. What goes away

**From P:** All 15 checkers, proof clauses, static-obligation checker, 54k machine backend, and manual resumable-writer machinery.
**From Q:** Nearly all of Q’s equivalence solver and heuristic recipes (`split`, `carry`), replaced by ~25 once-proved constructive transforms.

### 6. Weakest assumption & 1-day kill experiment

**Weakest assumption:** A small (~25-rule) schedule catalog covers real systems optimizations across a layout engine, JS engine, DB, and OS without either exploding into a 50k-line compiler or forcing most hot code out of the model.
**1-day kill experiment:** Take the 10 hottest tuned functions from Exact3, [our SQL database]'s ordered map, and the maze/choices trials; attempt to express every speedup (>5%) using a fixed 15-rule catalog.
**Kill numbers:** Kill if fewer than **7 of 10** functions reach within **5%** of hand-tuned Rust speed without inventing per-application schedule rules.

---

## Final Two Answers

### Which idea to try first, and confidence (0–100)

**Try Idea 1 first—starting with its Unified Trace Oracle (compiled diff-fuzzer + adversarial DST device suite) on your existing codebase on Day 1 before writing any new frontend.** That immediately tests the highest-leverage bet against your real bug distribution (9/10 outside-world/state bugs) and can be pointed at either Idea 1’s 1-page core or Idea 2’s Flat Rust depending on whether Idea 2’s 1-day build-speed test passes.

**Confidence that Idea 1 is a genuine simplification and not the same work moved elsewhere: 70/100.** I am ~90% sure that killing P’s 15 checkers, compile-time refusals, and multi-semantics lowers real complexity while catching far more real bugs via adversarial DST. The missing 30 points are two real risks I am unsure about: (a) a minimal language without generics/traits tends to grow features when asked to carry a JS engine and an OS, and (b) unbounded equivalence proving on arbitrary loops can still creep back toward Q’s recipe sprawl if you let it—so you must keep Layer 2 strictly opt-in (for hot kernels, safety check elision, and small laws) rather than chasing 100% unbounded proof coverage.

### Most tempting simple design rejected, and why

**"Drop all static proving completely—just use Flat Rust (or Zig) + compiled coverage-guided differential fuzzing + adversarial DST + dual-agent brief comparison."**

Your own numbers almost force this conclusion: agents made 0/210 refactoring mistakes, aimed compiled runs caught 68/68 planted mutations, no proof has yet caught a real bug that runs missed, and deleting all provers removes ~75,000 lines and >40 soundness bugs overnight.

I rejected it for one structural reason in your premise: **people here do not review code—only tests, rules, and reports.** Without even a small, opt-in, certificate-checked proof kernel on hot kernels and laws, you cannot let autonomous agents rewrite SIMD/inline-`asm` kernels or strip bounds checks unattended and *know* they didn’t introduce a rare-input trap (like `i as u32 + 1` at `2^32`, which fuzzing will never trigger), a linked-binary miscompilation, or an unbounded lookahead violation. Keeping proofs **off the edit path, small, and opt-in** captures 90% of the zero-prover simplicity without giving up unattended agent tuning.
