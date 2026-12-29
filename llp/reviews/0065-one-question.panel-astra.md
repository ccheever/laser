# LLP 0065 panel answer — Astra 6.3

**Reviewer:** Astra 6.3 (`gpt-6.3-astra`) through Codex, max reasoning effort, read only, no subagents, a new session in an empty folder
**Date:** 2026-12-22, 03:50 to 04:02 local time. Two earlier calls with the same message, at 03:15 and 03:43, were cut by the client's limit of five idle minutes and gave no answer. The third had a longer limit
**Redactions:** None in the answer. In what was sent, personal names, link targets to local files and the "Related" and "Author" lines were removed, and so were LLP 0064's Review and Replay sections.
**Method:** One pass. Every seat got the same message and saw no other seat's answer. It had the attachments below and no access to the repository.
**Outcome:** One idea, "give the library the loop", 76 out of 100. [LLP 0065](../0065-one-question.rfc.md#the-ideas-and-what-became-of-them) says what became of it. This answer does not accept the Draft.
**SHA-256 of the answer:** `0902e50025035bb873015d4b3809bcbd567631b8db58df5b9e92c082e34297ed`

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

## 1. Give the library the loop

Write a program as a decision about one item, one reply or one request for more room, with all the state needed for the next decision in an ordinary record. Give the library the job of repeating that decision, and prove its repetition rules once.

The insight is that **you get to choose where the induction goes when you design the program**. Q spends much of its effort discovering where two independently written programs could have put it.

I would make this the organizing principle of a smaller typed P. Ordinary handwritten loops remain available. I would give up trying to prove arbitrary edits to them.

## 2. What an author knows

- Records with explicit layout, tagged unions, fixed arrays, slices and checked signed and unsigned arithmetic.
- Local storage, caller-supplied storage, explicit allocation, and call-scoped `read` and `edit`. Bounds and exclusivity are enforced dynamically where necessary.
- Functions, `if`, `match` and one ordinary loop.
- A decision takes a record and an event and returns a record and an action. An action can finish, emit something, ask for input or request an operation outside the program.
- Library routines repeat decisions. Examples include accumulating a result, applying a batch atomically and writing into successive output buffers.
- Optionally, an ordinary function says what a record means. This is useful when changing its representation.
- Examples and rules are ordinary calls and functions. A rule that traps has failed.

There is one additional convention for authors who want machine control. They can supply a small assembly implementation of a function.

The listings below use P-like pseudocode with records passed by value and statically bound library functions. I would add those conveniences. They require no user-written compiler extensions.

### What the tool contains

**One compiler.** Keep P's typed front end, checked operations, resident execution engine and C emission. Delete the requirement to establish proof obligations before execution.

**One search.** Run a program with a sequence of input choices. Choices include arguments, buffer capacities, completion order, device replies and power losses. Save interesting sequences, branch from saved states, shrink discrepancies and replay them in compiled code. A model of a particular device is ordinary executable code supplied alongside that device.

**One deliberately limited proof facility.** A decision that operates on fixed-size values, with no loops except those of fixed small size, can be represented by an acyclic graph of word operations. Take that graph directly from the compiler. Include failure and observable writes in its result.

For a proposed relationship `R` between two representations, check three things.

1. Their initial states satisfy `R`.
2. For any related states and any permitted event, the decisions produce equal observable actions and related successors.
3. They finish or fail together, with equal observable results.

Equality of records is the default relationship. A supplied function such as `locks(slots)` gives another. A rule is checked by running a decision alongside an observer that reports violations.

Use a proof-producing bit-vector solver and an existing theorem checker. The theorem should refer to the actual decision graph. Prove the library's induction arguments once in the same checker.

No invariant guessing, loop alignment, recipe search, source reconstruction or solver model of the whole heap. If a decision is too large, the answer is `open`.

This confines the difficult proof work to a small fragment in which multiplication, arbitrary bit packing and unusual representations are perfectly legitimate questions.

### What is trusted

For a theorem about the decision graph, the theorem checker and the definitions of the graph and library routines. For application to native execution, also the compiler's lowering, C emission, Clang, the runtime and foreign boundaries. For a claim about a disk, the stated device assumptions.

The solver's search and the testing strategy need no trust. A device model can be wrong even when every theorem about it is right.

I would keep that distinction conspicuous in reports.

## 3. The five tasks

The following are proposed reports, not experimental results.

### T1. Settings

The author writes the condition and the change.

```text
type Slots = u32[8]

fn allowed(read a: Slots, w: u32) -> bool {
    let k = w >> 24
    if k >= 8 { return false }
    return true
}

fn put(edit a: Slots, w: u32) {
    a[w >> 24] = w & 0xffffff
}

apply = atomic_batch(allowed, put)
```

The entire meaning of `atomic_batch` is this library implementation.

```text
fn atomic_batch(edit a, read words) {
    var work = a
    for i in 0..words.len {
        if !allowed(work, words[i]) { return i + 1 }
        put(edit work, words[i])
    }
    a = work
    return 0
}
```

The change is one line in `allowed`.

```diff
-   return true
+   return a[k] != 0
```

The first two mistakes have ordinary witnesses.

```text
differs   writing directly into a
          a[0] = 1, words = [0, 0x08000000]
          both return 2
          required a[0] = 1, observed 0

differs   checking locks against the initial a
          a[0] = 1, words = [0, 0]
          required refusal at 2, observed success
```

Now take the faster version that defeated Q. There is a useful general library operation here. Validate a sequence using a smaller representation of the state, then replay the accepted changes on the real state.

```text
fn locks(read a: Slots) -> u8 {
    var m = 0u8
    for i in 0..8 {
        if a[i] == 0 { m = m | (1u8 << i) }
    }
    return m
}

fn preview(m: u8, w: u32) -> Reject | Accept(u8) {
    let k = w >> 24
    if k >= 8 { return Reject }
    let b = 1u8 << k
    if (m & b) != 0 { return Reject }
    if (w & 0xffffff) == 0 { return Accept(m | b) }
    return Accept(m)
}

fast = preflight(locks, preview, put)
```

The library checks a single equation for an arbitrary array and word.

```text
preview(locks(a), w) =
    if allowed(a, w)
        Accept(locks(put_copy(a, w)))
    else
        Reject
```

It also checks that the accepted update cannot trap. These are small finite questions. The theorem for `preflight` establishes the rest, including the first rejected position and unchanged caller memory on rejection. It requires immutable input throughout both passes.

```text
same    fast and apply, every batch length
never   either implementation traps on valid arguments
```

The author supplied the useful abstraction in eight lines. I would gladly pay those eight lines to retire a substantial part of Q.

### T3. Commit

Here I would change the experimental disk format. This is the most consequential part of my proposal.

**Make the publication decision one bit wide.**

Give each logical page two physical homes. Keep two manifest pages or extents containing the epoch and one bank bit per logical page. Give each root slot a separate publication bit in its own isolated disk failure unit. A root implicitly names its corresponding manifest.

The active root is `r[0] ^ r[1]`.

| Root bits | Active manifest | Next publication |
|---|---:|---|
| 00 | 0 | Flip bit 1 |
| 01 | 1 | Flip bit 0 |
| 11 | 0 | Flip bit 1 |
| 10 | 1 | Flip bit 0 |

All the complicated information goes into the data written before the first sync. Publication changes exactly one bit, even when the epoch crosses a boundary involving sixty-three carries.

This costs extra reserved space and changes the file format. It removes the question of whether a torn root containing several independently changing fields happens to describe a third state.

Assume an initially formatted database, one publisher, no reuse of pages still held by readers, and a known maximum physical failure unit. Preallocate and isolate the storage accordingly. A torn write can retain any mixture of old and new bits in its target. A successful sync makes the preceding fresh, complete writes durable. A failed sync gives no such assurance.

The author's job record contains the working manifest, the two bits, the target slot, the outstanding operation and caller-supplied request storage.

```text
fn begin(read db, read dirty, edit j) {
    if db.map.epoch == U64_MAX { return Refused }

    j.r = db.r
    j.m = db.map
    j.t = 1 ^ j.r[0] ^ j.r[1]
    j.m.epoch += 1
    j.requests.clear()

    for k in 0..PAGE_COUNT {
        if dirty[k] is Page(p) {
            j.m.bank[k] ^= 1
            let addr = page(k, j.m.bank[k])
            j.requests.push(Write(addr, p))
        }
    }

    j.requests.push(Write(manifest(j.t), j.m))
    j.r[j.t] ^= 1
    return wait(Data, Batch(j.requests))
}

fn reopen(file) {
    return wait(Drain, Quiesce(file))
}
```

`dirty` contains the final value of each changed page. The job owns the working state until completion. `wait` is just a constructor for an outstanding request and the phase to resume in.

```text
fn next(edit j, reply) {
    if !reply.complete {
        return Held(j.file, Maybe)
    }

    match j.phase {
        Data =>
            return wait(DataSync, Sync)

        DataSync =>
            return wait(Root, Write(flag(j.t), j.r[j.t]))

        Root =>
            return wait(RootSync, Sync)

        RootSync =>
            return Ready(j.r, j.m, Acknowledged)

        Drain =>
            return wait(Flags, ReadBothFlags)

        Flags => {
            j.r = reply.bits
            return wait(Anchor, Batch([
                Write(flag(0), j.r[0]),
                Write(flag(1), j.r[1])
            ]))
        }

        Anchor =>
            return wait(AnchorSync, Sync)

        AnchorSync =>
            return wait(Load, Read(manifest(j.r[0] ^ j.r[1])))

        Load =>
            return Ready(j.r, reply.manifest, Opened)
    }
}
```

A complete batch means every request completed in full. Requests may finish in any order. A short operation, error or cancellation puts the file into `Held`. Its only operation is resolution through `reopen`. Outstanding buffers remain owned until quiescence. A failed recovery remains held.

The state of the file handle enforces this restriction, including across aliases. After process death, opening the file always takes the recovery path.

**Why rewrite both flags on recovery?** A warm read may reveal a publication that a failed sync left in cache. Another sync alone might never persist it. Conversely, the uncertain bit might belong to the slot that the warm read makes appear inactive. Freshly rewrite both observed bits and sync before exposing anything.

At most one of those two bits can disagree between the possible durable and visible states. Interrupting this recovery therefore still selects one of the same two manifests. Neither manifest's dependencies are destroyed during recovery. That is why these two writes can share a sync.

The independent rule I would review is about logical contents.

```text
Initially              possible = {A}
Begin writing B        possible = {A, B}
Acknowledged           possible = {B}
Refused                possible = {A}
Maybe or power loss    retain possible
Opened X               require X in possible
                       possible = {X}
```

`X` includes the epoch and actual values of all logical pages. Add a requirement that a valid commit under fault-free operation succeeds. Continue after every successful reopening, including another power loss before another commit.

A report for the tempting shortcut of omitting the anchoring writes would read something like this.

```text
violates stable reopening

    durable epoch 7
    prepare epoch 8, sync succeeds
    publish new bit, visible in cache
    sync fails, publication remains undurable
    commit returns Maybe
    warm reopen reports epoch 8
    power loss
    cold reopen reports epoch 7

    expected epoch 8
```

I would expect the finite proof facility to establish the selector protocol and its recovery invariant under the stated model. The invariant says that before publication the incumbent is protected, and afterwards each possible selector names a complete durable snapshot.

I would initially report `open` for the connection between that theorem and the complete page allocator, address calculations, actual driver and operating system. Run the crash search on those implementations.

The attractive research question is whether checking one arbitrary logical page alongside the selector suffices to close most of that gap.

### T2. Line feeds

The decision increments an absolute position and emits the old position on `0x0a`. The library owns a single pending output, drains it before consuming another input, and saves it across zero-capacity calls. Its tests include an empty final input and another drain after completion.

### T4. Sum by hand

Use a wrapping scalar decision. Compare a four-word decision with four compositions of the scalar one, with the scalar routine handling the tail. Supply a small assembly leaf for `madd` or an accumulator in `w8`, and check its actual linked instructions and register operands.

### T5. Values

Use `Null | Integer(i64) | Text(length, bytes[23])`, checked arithmetic returning an error, and fixed-size comparison. Write SQL truth as two nine-entry tables over false, unknown and true. The false/unknown cell of AND is false. The table is executable and reviewable in its entirety.

## 4. The thirteen points

| # | What survives |
|---|---|
| **1. Writing** | Authors frequently write only a decision. No proof failure prevents execution. Ordinary typing and memory safety still apply. Speed against Rust needs a blind trial. |
| **2. Memory** | Explicit layouts, storage and allocation. Checked access. No tracing collector or lifetime parameters. Foreign and assembly boundaries require trust. |
| **3. Edits** | Search across arbitrary compiled programs. Universal answers for decisions and their library compositions. Give up universal answers for most unrelated handwritten loops. |
| **4. Tuning** | Check one decision against another, or several consecutive plain decisions against one larger decision. Transfer observational rules through proved equivalence. |
| **5. Rules** | Machine-checked induction for the supported fragment. Authors sometimes supply a view of state or an invariant. General application correctness remains open. |
| **6. Stops** | Traps are observable outcomes. Prove their absence where supported. No general termination claim. |
| **7. Outside** | Requests and completions are decisions' observable actions. Exercise failure, uncertainty, cancellation, concurrency and repeated recovery with executable models. |
| **8. Pieces** | Continuations are ordinary records. For migration, supply a conversion and check preservation of meaning and future decisions. No automatic migration between arbitrary representations. |
| **9. Machine** | Assembly leaves and linked byte and operand checks. Give up P's general proof of complete linked machine execution. |
| **10. Work speed** | Replace decision graphs in the resident engine immediately. Compile optimized native code asynchronously. Measure the 100 ms target, including loading. |
| **11. Neighbors** | Keep P's shared-memory layouts and C ABI. Export records, slices and checked handles usable from TypeScript. |
| **12. Cost** | Record maximum offset touched as another result of a decision. Prove bounds on logical loads where possible. Run paired application benchmarks independently of correctness and flag large regressions. |
| **13. Parts** | Prove the caller against the public decision and its state meaning. Reestablish that relationship for a changed supplier. Preserve the caller's theorem while its assumptions remain unchanged. |

**Beating Rust** remains an empirical ambition. Compile library loops with static specialization and inlining. Let authors try different physical representations, wider decisions and layouts without rewriting the surrounding control flow. Compare against Rust given the same changes, including memory and integrated application costs. I see no inherent runtime advantage yet.

## 5. What disappears

From P, remove proof clauses, specialized loop syntax, separate comparison commands, order files, caller-law bindings, proof-hint management, writer derivation machinery and most of the machine verification project.

From Q, remove both source readers, inferred loop invariants, loop alignment, rewriting recipes and the ambition to prove every refactoring.

There is one interactive command. It runs the examples, searches for discrepancies, measures costs and displays whatever proofs have finished.

The main expense that remains is writing good library routines and independent models. Count every line of them. If each application needs another substantial library theorem or a private extension to the solver, this proposal has failed.

## 6. The weakest assumption and a one-day test

The weakest assumption is that the state worth reasoning about can be made small without quietly transferring all the difficult reasoning into a trusted library.

I would test that on T3 before building a compiler.

Use two logical pages with two homes each, two manifests and two publication bits. Give pages distinct old, new and torn contents. Represent cache and durable storage separately. Include failed syncs whose cached writes remain undurable through subsequent syncs unless rewritten.

Write the controller and the independent logical rule as finite transitions. Use an existing bit-vector solver to check an arbitrary turn, including interrupted recovery. Allow **at most 20 additional lines of author-supplied invariant**, beyond the device model and logical rule. Permit no database-specific solver code.

Require the correct version to close under induction. Then remove each sync separately, publish before the data fence, acknowledge a failed publication, omit recovery anchoring, and overwrite a live page.

**Kill the proposal as a general proof design if the correct controller remains open after a day, requires more than 20 invariant lines, or any of those six faults receives a universal pass.**

The executable library might still be worth keeping.

## Which would I try first?

The decision library, starting with T3 and then T2. **76/100** that it is a real simplification. My confidence is higher in the programming model than in how far the small proof facility will reach.

## The tempting design I rejected

A superb compiled differential fuzzer and nothing else. The 210 edits make a strong case for it. But the largest prospective saving is proving a reusable piece of control flow once, then letting every subsequent author omit that code. A fuzzer alone leaves that saving on the table.
