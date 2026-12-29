# Eight guarantees, as Astra would build them

`gpt-6.3-astra` at its highest effort, 2026-12-25, for LLP 0068.022. It could read the compiler, the guide and the kernel in `one/raw`, with names of projects replaced, and ran nothing. It hadn't seen the RFC. Its answer is here as it came. Line numbers are those of that day.

What was tried afterwards is in LLP 0068.004.000 and 0068.022: the `memcpy` in place of a device, the cast to a device, the packed record and the `calloc` when a list is dropped were all there.

## The question

You are asked for an independent design. Read only: do not edit files, spawn agents, clone anything or run remote commands. You may read the files in this folder and run nothing that writes.

The folder has the compiler of a small systems language called S. Start with r/README.md (the language), then r/guide/machine.md, r/guide/proofs.md, r/raw.py, r/promised.py (promises about shipped machine code), r/own.py (ownership), kernel-example/kernel.lsrr (a freestanding ARM64 program), and what else you need. Authors of S are AI agents. Priorities, in this order: correctness, top speed of what ships, effort of the author, everything else. A bounded model checker (`stops`, `check`) proves facts written as `needs`, `gives` and laws. S compiles through C and Clang.

We want unusually strong guarantees for systems programs. The list:
 1. execution paths that provably allocate nothing, enforced by the compiler
 2. bounded stack use, enforced
 3. explicit memory layout and hardware access
 4. ownership of resources enforced at compile time (also: a handle must be closed, exactly once)
 5. machine-checkable constraints on permissions and effects
 6. freestanding ARM64 programs (a first version exists: `raw`, `--target arm64-bare`)
 7. buffers that change owner without a copy, between threads, processes, drivers, a renderer and the display. One full-screen copy at 1080x2400, 32 bit, 120 Hz is 1.24 GB per second
 8. one definition of an operation from which come its programming interface, its interface between processes, its binding to a button in a user interface, its interface for AI agents, the permissions it requires and its audit record. A person who taps a button and an agent that asks reach the same operation, with other identities and other authority

For each of the eight, briefly:
 a. what S gives today, with the file or sentence that shows it, and where that falls short
 b. the strongest guarantee worth having, as one precise sentence that could be true or false of a program
 c. the smallest design that gives it. Prefer to extend something that is there (`ships`, `needs`/`gives`, one owner, `raw record`) to a new concept. Say if the language needs no change
 d. two small programs that a naive version of the check would wrongly accept. This is the most valuable part: think about indirect calls, `extern`, `raw`, interrupts, failure paths, generic functions, what Clang adds or removes, and a second handle for the same thing
 e. a test with a number that decides whether it is kept

Then: which two would you build first, and why; which of the eight don't belong in the language at all, but in a library, a tool or an operating system; where two of them are really one mechanism; and what should wait for a successor of S because S's shape is wrong for it. Say what you are unsure of. At most 2,500 words in all, plain English, no preamble.

## The answer

### 1. Paths that allocate nothing

**Today.** `r/stops.py:1312–1346` counts functions that might stop for lack of memory. It ignores drops (`:686`). `r/promised.py:30` even lists `malloc` among calls compatible with `ships no check`.

**Guarantee.** From entry to return or halt, including failure handling, callbacks and permitted interrupts, no execution requests dynamic storage, even unsuccessfully or from a thread-local cache.

**Design.** Add `ships no alloc`. Mark allocation primitives, including private pools, and propagate their effects through the final program. Give lists an operation that appends if there is room and otherwise returns `Full` without trying to grow. Put preparation outside the promised function. `r/roomy.py` already knows how to separate turns that have room from those that need more.

**Two programs to refuse**

- `fn repeat(edit a: T[+], x: T): a.add_many(2, x)` with space already reserved. For `T = u32` this works. For a record containing nonempty text, `r/lists.py:258–260` generates deep copies.
- `fn discard(edit xs: u8[+]): xs = []` on a thread receiving its first small list. Dropping the old value reaches `free_`, which can call `pieces_new_`, which calls `calloc` (`r/pieces.h:48–69`).

**Keep if** both fail to build, the corresponding fixed-storage versions pass, and one million calls on fresh and warmed threads incur zero allocation attempts and zero extra hot-path instructions.

### 2. Bounded stack

**Today.** `r/laser.py:room` compiles a separate assembly file with `-fstack-usage`, estimates call chains and excludes external functions and libc. `r/stops.py` reports above 512 KiB. The estimate doesn't describe the bare kernel's interrupt stack.

**Guarantee.** With N bytes available below its entry stack pointer, a function never moves the pointer or accesses new stack storage below that limit, including every permitted nesting of exceptions.

**Design.** Add `ships stack 4096`. Follow stack adjustments and stack-relative accesses in the linked instructions. At each call add the callee's peak to the depth there. A tail jump inherits the actual remaining depth. Include alignment, spills, probes and failure handlers. Add interrupt costs wherever interrupts are enabled, accounting separately for switched stacks. Refuse unknown adjustments and growing call cycles without a proved depth bound. The prover's default of 1,000 calls is no bound by itself.

**Two programs to refuse**

- `pub fn poll() -> u32: return drive() + 1`. `drive` is C calling a registered function pointer that happens to be `poll`. Each visible frame is small.
- A 3,904-byte live frame is interrupted. `kernel-example/kernel.lsrr:137` reserves 192 bytes. `interrupted` saves one more register pair. Total 4,112 bytes.

**Keep if** a synthetic 4,096-byte chain passes, the same chain with 16 more bytes fails, and measured stack use never exceeds the reported bound under 100,000 injected interrupts.

### 3. Layout and hardware access

**Today.** `r/program.py:size`, `even` and `typedef` give records made entirely of numbers consecutive bytes. `r/bind.py:88–113` checks sizes and offsets for bindings. `raw record Serial` describes an imagined device state. Its actual register addresses live in assembly. `r/raw.py:settle` checks the shape of that assembly, barely its contents.

**Guarantee.** On the named machine, each specified representation has exactly its declared size, alignment, offsets and byte order, and each execution performs precisely the specified device accesses in address, width, direction, value and order.

**Design.** Extend `size` with constant queries for offset and alignment. Generate padding, byte-order conversions and accessors from a register table. Keep the `raw record` as the behavioral model. Give each accessor a checked instruction sequence, including required barriers, following `r/asm.py:missing`. Treat device accesses as observable throughout optimization. Reject ordinary memory views of devices.

**Two programs to refuse**

- A 16-byte descriptor with `flags: u32`, `address: u64`, `_: u32` passes a size assertion. The controller expects the address at byte 8. S puts it at byte 4.
- `fn emit(x: u32) -> u32: return x` has a `raw` body that also writes the serial port. A loop executes `dst[i] = emit(src[i])`. An optimizer following the ordinary body can eliminate every write while preserving every result. `r/own.py:857–884` is a place I'd test immediately.

**Keep if** 1,024 generated layout cases agree with an independently specified byte image, and loops of lengths 0 through 129 produce exactly the expected device trace, with no extra instructions over equivalent handwritten accesses.

### 4. Ownership and exactly one close

**Today.** Ownership lives mainly in `r/program.py:owns` and `r/lists.py`. Owners move, leave zeros and get dropped on block exits. `r/own.py` actually optimizes loops. A numeric handle remains freely copyable. Even the machine guide warns that two records for the same device know nothing of each other.

**Guarantee.** Every successful acquisition creates exactly one live ownership obligation, which moves intact, permits no use after consumption and is consumed by exactly one close before the owning job finishes, including on failure.

**Design.** Extend ownership to an opaque record with designated acquisition and consuming close functions. Only those primitives can create a live handle or discharge its obligation. Forbid `copy`, byte views and implicit duplication recursively through containers. Give `take` an empty state distinct from every valid handle, including descriptor zero.

Reuse `lists.ends` for infallible cleanup. For fallible close, specify whether failure consumes the handle or returns ownership through `fails`. Check every exit and overwrite. Require proof against stops and perpetual retention where eventual close is promised. Process death needs OS cleanup.

**Two programs to refuse**

- `open → take(edit h) → queue.add(temporary) else: return`. The move succeeds before the insertion fails. The temporary still owes a close.
- `a = adopt(7) → b = adopt(7) → close(a) → open() → close(b)`. Each variable closes once. The last close may destroy the newly opened resource. Adoption must consume a unique grant. A genuine OS `dup` creates another obligation.

**Keep if** all 256 combinations of failure at eight acquisition, transfer and cleanup steps leave exactly one close per acquisition, with zero runtime ownership checks for local moves.

### 5. Permissions and effects

**Today.** `r/once.py:ordered` already walks callees for forbidden effects. `r/pure.py` similarly investigates repeatability. `needs` disappears from builds, and `pub` cannot have it (`r/guide/proofs.md`). Neither supplies authority.

**Guarantee.** Every externally observable operation belongs to the entry's allowed effects and exercises authority valid for that principal, action and exact resource when the operation takes effect.

**Design.** Infer sets of effects after generic specialization. Allow an upper bound such as `ships only timer.read, serial.write`. Compute the union through calls until it stops changing. Give each privileged primitive an opaque authority argument, lent like any other owner. Check static permissions at compilation. Check revocable grants at the authoritative operation, atomically with use. Interrupts have their own grants.

**Two programs to refuse**

- `var words: u32[2]` followed by `edit g = words as Gate` and `open(edit g)`. `r/places.py:p_as` appears to check byte size without excluding devices. The kernel's ordinary `open` says `pass` while its assembly enables interrupts.
- `if allowed(user, target.load()): erase(target.load())`. Another thread changes the target between loads. A proof that permission was checked somewhere says too little.

**Keep if** a matrix of two principals, two objects, two rights and four call routes produces all 32 expected decisions, with zero unauthorized effects and no extra instructions for statically established rights.

### 6. Freestanding ARM64

**Today.** `r/raw.py:38–60` builds a freestanding ELF with Clang and LLD. `r/bare/bare.h` supplies memory routines and the stop path. Startup, exception vectors and register preservation remain handwritten. `r/tests/raw.py` already has unusually useful mutation tests.

**Guarantee.** Given the declared board's reset conditions, the image loads entirely within its assigned memory, initializes its required state without host services, and every enabled exception enters the intended handler and either restores the interrupted state exactly or enters a declared terminal path.

**Design.** No language change. Add a board description and a verifier to the target tool. Generate startup, stack reservations, zero initialization, vectors and interrupt save/restore from it. Validate the linked segments, entry, instruction set, imports, vector offsets and register effects. Require interrupt-visible storage to remain alive until interrupts are disabled and outstanding handlers finish.

**Two programs to refuse**

- `irq` saves `x8,x9`, calls S and omits their restoring `ldp`. The interrupt still returns and can pass every timer law.
- `fn arm()` creates a local `Clock`, calls `listen(shared c)` and returns. The kernel's `listen` saves its address in `tpidr_el1`. The next interrupt uses an expired stack address.

**Keep if** all 10 QEMU boots meet the existing 20-tick, 190–210 ms criterion, both stop tests report their lines, the register test reports zero changes, and both defects above fail before boot.

### 7. Zero-copy ownership transfer

**Today.** `take` transfers list storage locally. `r/share.py` provides acquire/release `handoff` operations. The threads guide explicitly says no tool examines what several threads do together. Neither mechanism controls page mappings or outstanding device reads.

**Guarantee.** Every successful handoff preserves the same backing pages and byte range with zero payload copying, makes prior writes visible, and prevents conflicting access until every previous user, including hardware, has relinquished access.

**Design.** Use 4 for a buffer token. A library lends short-lived slices while the token is held. A kernel-owned table records pool, slot, generation, owner, range and format. Transfer the token through a queue, with a defined owner even while delivery is pending. Failed sends retain ownership. Revoke old mappings and device access, perform required cache maintenance, and wait for completion fences before reuse. Require compatible formats and strides at allocation. Refuse incompatible transfers.

**Two programs to refuse**

- `b = duplicate_mapping(a) → send(take(edit a)) → paint(b)`. The sender lost its S handle while retaining writable access to the pages.
- `present(f) → driver queues a copy into aligned scratch → signal submitted → repaint(f)`. No application `memcpy` occurs. There is a full-frame copy and potentially a race with the copy engine.

**Keep if** 12,000 frames of 10,368,000 bytes sustain 120 Hz on the actual display path, with zero payload bytes copied, zero premature reuses and zero accepted stale completions. Trace physical backing and device copy commands.

### 8. One operation, every interface

**Today.** `r/bind.py`, `r/js_types.py` and `r/program.py:door` already derive several interfaces from declarations. They lack a stable wire identity, authenticated caller, policy and audit semantics.

**Guarantee.** Every invocation through any interface reaches the same versioned operation with canonical arguments and authenticated authority, and each committed request has exactly one matching durable audit outcome.

**Design.** No language change. Generate from one operation definition containing the S request and result types, stable operation and field numbers, required rights, button label, agent description and audit fields.

For `Append.v1(document, text)`, generate the local API, IPC codec, button binding and agent schema. All enter one dispatcher. It obtains identity from the transport, intersects an agent's authority with its delegation, validates an immutable request and calls a private implementation. Bind retries to identity, request ID and arguments. Commit the change and audit record together. Record denials too. External effects need an idempotent recipient or a recoverable journal.

**Two programs to refuse**

- `button → authorize → append` alongside `agent → exported append`. Both call the same implementation. Only one passes through authorization.
- `append → commit → crash → audit`. Retry appends twice and records once. A shared request type prevents neither error.

**Keep if** 10,000 requests replayed through all four interfaces give identical outcomes under identical grants, with zero unauthorized changes and exactly one committed change and audit outcome per accepted request across injected crashes.

### Build order and boundaries

**Build 1 and 2 first.** Both can reject a bad release without adding instructions. Together they force the compiler to understand what actually ships.

Extend `r/promised.py` with one conservative traversal of the final linked image. Include exported wrappers, every specialization and processor version, cold paths, compiler-generated helpers, tail jumps, worker callbacks and interrupt entries. Follow `stops` into its handler even though today's `no call` explicitly exempts it. Refuse unresolved targets. A C file or provisional link cannot earn the final guarantee. Report the shortest offending path with source lines and machine addresses.

For proofs used as build conditions, require closed results for every dependency. `check` returning success is insufficient. List every trusted external implementation and bind its assumptions to the exact build.

**Several requests share machinery.** Allocation freedom is an effect restriction. Stack use is a numeric calculation over the same execution paths. Buffer transfer is resource ownership extended across protection boundaries.

Keep layout, ownership and static effect checking in S. Put device descriptions in generated libraries, board verification in target tools, transfer enforcement and revocation in the OS, and operation generation in a tool with an authoritative runtime.

**Leave general escaping loans and proofs of asynchronous protocols to a successor.** S deliberately forbids returned loans, restricts owners across `wait`, and reasons about shared loads largely in isolation. Proving arbitrary overlapping CPU and device lifetimes would need a different model of execution.

I'm least certain about the optimizer and byte-view cases in 3 and 5. Both are concerns from reading the source. I ran no compiler or tests. The numerical gates above are proposed acceptance criteria.
