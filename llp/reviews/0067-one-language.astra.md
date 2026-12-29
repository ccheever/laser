# LLP 0067 panel answer — Astra

**Reviewer:** Astra 6.3 (`gpt-6.3-astra`), max reasoning effort
**Date:** 2026-12-22, 14:42 to 14:57 local time
**Method:** One pass. Both seats got the same message and saw no other seat's answer. They had no access to the repository. They answered the request, not LLP 0067, which was written afterwards.
**Outcome:** 0 out of 100 as unconditional guarantees, 25 as engineering targets. The proofs are the most likely to fail. This answer does not accept the Draft.
**Redactions:** None. Headings are two levels lower here than in the answer.
**SHA-256 of the answer:** `efcfbb784ff8ddc682fad854f8923b676f466f8ff95739ad5f24492e34149adf`
**SHA-256 of the request:** `20a26270eccec996b54c4ec7b0f0cdd028f8b52a5247bde11b7f392b85074014`

The request is printed in full in [Neon's answer](0067-one-language.neon.md#the-request-in-full).

## The answer

### 1. A program is a sequence of observable steps

#### Four rules

**1. Stop the semantics at the next observation.** Running a function produces one of three things, together with its updated state.

```
Done(value)
Fault(site)
Request(operation, arguments, continuation)
```

A disk operation, shared atomic access, call into JavaScript and fuel suspension are requests. An ordinary function call needn't be one. Between requests, execution is a deterministic function of its inputs. The continuation is a mathematical object. Compiled code usually implements it with a return address and registers.

Pays for range, verification and cheap interoperation.

**2. Every mutable byte belongs to one owner. Lend facts about it until something can invalidate them.** A loan of an array gives its length and contents. A loan of a JavaScript object can give its shape and fields. A loan of an entire heap gives a byte array and whatever representation invariant its implementation establishes.

This is also the optimizer's rule for how long a fact remains true.

Pays for range, speed, verification and interoperation.

**3. Every operation has one executable definition. Everything faster is a replacement subject to the same test.** Given the same state and outside answers, does it produce the same observations, including the first fault, and equivalent updated state? A replacement can have a guard. Where the guard fails, run the definition.

A new representation supplies a correspondence between its physical state and the definition's values. An instruction replacement usually needs just an equation.

Pays for control, speed, verification and interoperation.

**4. A law is ordinary code observing executions.** Run it on examples, search for a counterexample, mutate the implementation under it, or prove it universally. The proposition stays the same throughout.

Pays for verification and few tokens.

The important economy is that **the boundary for borrowing, optimization, proof, simulation and foreign calls is the same boundary**.

### 2. The author model

Indentation, `record`, `sum`, `fn`, local type inference, checked arithmetic, half-open ranges. `?` propagates an error. `=>` makes a function. `assert` is executable.

Values move. Small copyable values copy. `&` lends for reading, `&mut` for changing. Loans can be local variables and arguments. They cannot be stored in an owning object. Their scope ends at last use. Where static analysis cannot establish exclusivity, the checked implementation uses a runtime loan.

`List`, insertion-ordered `Map` and UTF-8 `Text` own their storage. Destruction releases it. Closures own their captured values unless lent to a synchronous call. `Pool[T]` owns a collection addressed by generation-checked `Id[T]` values. Use these for cycles. `await` saves owners and resumes when an answer arrives. Foreign loans expire at a suspension.

`needs`, `gives` and loop `keep` introduce proof obligations. They have no authority to change execution. `old` denotes entry state. An ordinary build can run with every obligation outstanding.

The compiler reports inferred allocations, requests and possible faults per function. Authors can require bounds on any of them.

#### Taking control

Each line below is an independent directive. Names after the function name identify source bindings or expressions.

```
use layout(Row) = fields(latest,channel,unread)
use storage(inbox.g) = scratch
use check(find,b[i]) = keep
use check(find,b[i]) = erase
use loop(find,i) = lanes(16)
use register(wide.x) on arm64 = v4
use instruction(wide.low) on arm64 = cmhi.16b(k,x)
use body(find) when b.len>=16 = wide
```

`keep` requires the check in the resulting instructions. `erase` requires evidence. An unsatisfied directive appears in the build report and can fail a requested certification.

There is a necessary limit. An exposed wire layout, an observable allocation failure or a particular floating-point rounding rule belongs to the definition. Giving back control can preserve answers only within that definition. Physical storage choices must satisfy the same logical allocation contract.

### 3. Five programs

#### W1. Channel summaries

`JStr` is an immutable JavaScript string value. `JS[T]` is a live reference to a JavaScript value with expected interface `T`.

```
record Message(channel:JStr,author:JStr,unread:bool,time:f64)
record Row(channel:JStr,unread:u32,latest:f64)

fn later(a:f64,b:f64) -> bool
    return not isnan(a) and (isnan(b) or a>b)

export fn inbox(xs:JS[Array[Message]]) -> JS[Array[Row]]
    g=Map[JStr,Row]()
    n=xs.len
    for i in 0..n
        m=xs[i]
        k,u,t=m.channel,m.unread,m.time
        r=&mut g.entry(k,Row(k,0,t))
        if u
            r.unread+=1
        if later(t,r.latest)
            r.latest=t
    rows=g.drain_values()
    rows.stable_sort((a,b)=>later(a.latest,b.latest))
    return js(rows)
```

`entry` supplies the existing slot or inserts the given value. Channels with no unread messages remain. Latest includes read messages. Ties preserve first appearance. NaNs sort last. The unused author field is never fetched.

#### W2. Find the first special byte

The plain definition takes the bytes of a text.

```
fn find(b:&[u8]) -> size
    for i in 0..b.len
        if b[i]==34 or b[i]==92 or b[i]<32
            return i
    return b.len
```

The sixteen-byte implementation follows.

```
fn wide(b:&[u8]) -> size
    i:size=0
    k=u8x16(32)
    while b.len-i>=16
        x=load16(b,i)
        low=x<k
        j=first(low | (x==34) | (x==92))
        if j<16
            return i+j
        i+=16
    return i+find(b[i..])

use body(find) when b.len>=16 = wide
```

Vector comparisons produce all-bit lane masks. `first` returns the lowest matching lane or 16.

For Arm64 add exactly one line.

```
use instruction(wide.low) on arm64 = cmhi.16b(k,x)
```

This selects `CMHI Vd.16B,Vk.16B,Vx.16B`, unsigned greater-than with the constant as the left operand. Register allocation remains free.

The common theorem is that the returned index is the first satisfying position, with length as sentinel. The loop invariant says the consumed prefix contains none. A reusable lane theorem establishes that `first` on the mask has the same meaning. There are no out-of-bounds loads, including on the tail.

#### W3. Insert into a sorted page

A 4,096-byte page, with duplicates allowed. Insert before equal keys. A full page returns the insertion position unchanged.

```
record Page(n:u32,a:[u32;1023])

fn keys(p:&Page) = list(p.a[..p.n])

fn put(p:&mut Page,k:u32) -> (pos:u32,added:bool)
    needs p.n<=1023 and sorted(keys(p))
    gives p.n<=1023 and sorted(keys(p))
    gives pos==count(old(keys(p)),x=>x<k)
    gives added==(old(p.n)<1023)
    gives added implies
        bag(keys(p))==bag(old(keys(p)))+bag([k])
    gives not added implies p==old(p)

    n=p.n
    l,h=0u32,n
    while l<h
        keep l<=h<=n
        keep all(p.a[..l],x=>x<k)
        keep all(p.a[h..n],x=>x>=k)
        m=l+(h-l)/2
        if p.a[m]<k
            l=m+1
        else
            h=m

    if n==1023
        return l,false
    copy(p.a[l+1..n+1],p.a[l..n])
    p.a[l]=k
    p.n=n+1
    return l,true
```

`copy` has snapshot semantics for overlapping ranges. `bag` counts multiplicities.

The tool infers the decreasing quantity `h-l`, proves bounds and arithmetic, and applies library lemmas for ordered partitions, overlapping copy, concatenation and bags. `keys` and `old` need no runtime allocation in a proved build.

I would make this the acceptance test for proof automation. No author-written proof beyond those three invariants. A second implementation using linear search and concatenation supplies an independent differential law.

#### W4. A durable log

I'd spend an extra sync to avoid assuming atomic sector writes. One record occupies one data block and one separate commit block.

```
type Block=[u8;4096]
type Disk=TornDisk[Block]
record Log(d:Disk,n:u64)

fn open(d:Disk) -> Result[Log]
    n=0u64
    while n<d.len/2
        tag=(await d.read(2*n+1))?
        if tag!=fill[Block](1)
            break
        n+=1
    return ok(Log(d,n))

fn append(l:Log,x:Block) -> Result[(Log,u64)]
    i=l.n
    if i==l.d.len/2
        return err(Full)
    (await l.d.write(2*i,x))?
    (await l.d.sync())?
    (await l.d.write(2*i+1,fill[Block](1)))?
    (await l.d.sync())?
    l.n+=1
    return ok((l,i))

law durable(h:History[Disk,open,append])
    ack=Map[u64,Block]()
    for e in h
        match e
            append(_,x) -> ok((_,i))
                assert not ack.has(i)
                ack[i]=x
            open(_) -> ok(l)
                for i,x in ack
                    assert i<l.n and e.medium[2*i]==x
            _
                continue
```

`History` ranges over legal execution prefixes. The patterns match completed calls with their original arguments and results. `medium` is the model's durable state at that event.

The disk model starts with zero tags. An outstanding write may tear arbitrarily within its target block. Successful sync makes preceding completed writes durable. Failed sync promises nothing additional. Reset ends outstanding writes. Previously durable untouched blocks survive. A crash can interrupt any operation.

There is one writer. `append` consumes the log. An error releases no usable log capability. Reopening requires a reset or equivalent quiescence guarantee.

The induction is small. A commit block can change only after its data is durable. An acknowledgement requires both syncs. Recovery may expose an unacknowledged record. It cannot lose an acknowledged one under this model.

#### W5. Bounded image cache

`OrderMap[K,V,N]` is a fixed-capacity insertion-ordered hash table. `Image` owns a pixel buffer. The decoder supplies its exact allocation charge from a checked header.

```
record Cache(limit:size,used:size,
             m:OrderMap[u64,Image,1000])

fn cache(limit:size) -> Result[Cache]
    if limit<sizeof(Cache)
        return err(TooSmall)
    return ok(Cache(limit,sizeof(Cache),{}))

fn show(c:&mut Cache,k:u64,src:&[u8],
        draw:fn(&Image)) -> Result[void]
    im:Image
    if c.m.has(k)
        im=c.m.take(k)
    else
        h=header(src)?
        n=pixel_charge(h)?
        if n>c.limit-sizeof(Cache)
            return err(TooLarge)
        while c.m.len==1000 or n>c.limit-c.used
            _,v=c.m.pop_first()
            c.used-=v.charge
            drop v
        im=image(h)?
        decode_into(src,&mut im)?
        c.used+=n
    c.m.put(k,im)
    draw(&c.m[k])
    return ok()
```

Removing and reinserting makes the hit most recent. Eviction precedes allocation. The limit includes fixed table storage and charged pixel allocations. Caller-owned compressed bytes and decoder workspace are outside it. A failed decode may leave fewer cached entries.

`draw` is synchronous. The loan prevents eviction or reentrant mutation during drawing. No image reference can escape through the callback.

### 4. What a proof means

I would build **one proof-producing interpreter for the step semantics**, with a library of representation and instruction lemmas.

The compiler proposes correspondences between source positions and machine positions, including loop invariants. Symbolic execution advances each side independently until corresponding observations. Lean checks the resulting equations, frame conditions and progress arguments. Ordinary solver output is evidence only when checked.

Crucially, the theorem must refer to the actual source text and linked image. Parsing, binding, instruction decoding and relocation have checked relations to those bytes. Replaying a theorem about an incorrectly translated intermediate program misses precisely the failures you found.

| Subject | Rattle as described | Proposed guarantee |
|---|---|---|
| Functional behaviour | All inputs | Universal trace theorem under stated input and world conditions |
| Faults | Proved | First-fault semantics, with a separate absence-of-fault theorem |
| Termination | Full behaviour | Ranking proof or explicit infinite-trace argument where required |
| Unsafe code | Covered | Byte-addressed regions, explicit representation invariants and separation proofs |
| Heap | Covered | Owner operations proved once, custom allocators require their own refinement |
| Threads | Covered | Ownership transfer, locks, channels and sequentially consistent atomics, including their machine implementation |
| Floats | Covered | IEEE bit semantics, explicit rounding and contraction choices |
| Executable | x86-64 Linux | Start with Arm64 Linux, including linked vector instructions and runtime |
| Foreign code | Theorem lost | Conditional theorem across specified foreign operations, requiring isolation or trusted compliance |
| Stack and memory | No claim | Optional bounds on linked stack frames, live allocations and peak charge |
| Time | No claim | Fuel and instruction bounds where proved. No general wall-clock theorem |
| Persistence | No claim | Trace theorem relative to a stated device model |
| Effort | 2,600 extra lines for zlib | Unknown. Target fewer than 800 total extra lines on the same port |

The trusted base includes Lean's kernel, the correctness of the semantic definitions as descriptions of reality, and the hardware and environment assumptions. Clang and proof search need no place in that base for a certified image.

An uncertified foreign function with arbitrary write access can destroy the theorem.

I would also run counterexample search and mutation testing on proved programs. A correct proof of a weak law is a live defect. Reports should show surviving mutations, unexamined effects and a minimal failing execution.

### 5. JavaScript

The bridge has two fundamental operations. Hold a rooted identity, and temporarily borrow a representation of that identity. Only the engine traces its roots. Native owning values require no tracing.

| Value | Interpreted caller | AOT caller |
|---|---|---|
| Object | Resolve the NaN-boxed reference, guard shape, read known 32-bit slots, decode their tags | Pass a reference directly. Known fixed layouts allow ordinary field loads |
| Array of objects | Guard array kind, length and store. Load each slot and guard each element's shape | Use typed storage and element-layout facts where established. Otherwise use the same guards |
| String | Retain the string identity. Hash and compare Latin-1 or UTF-16 units directly, streaming ropes and slices | Same underlying string representation or a proven compatible specialized one |
| Number | Unbox the register value or decode an integer or boxed-double slot | Pass an integer or double in its native register where types permit |
| Returned list | Allocate the final ordinary array and shaped objects in the engine. Fill slots and apply barriers | Construct directly in the expected fixed layout where compatible, with materialization on escape if necessary |

`JStr` equality is by UTF-16 units, including lone surrogates. Explicit conversion to native UTF-8 must specify how malformed UTF-16 is handled. W1 needs no conversion.

A borrowed cage address lasts only through a region that cannot collect. Native scratch allocation can continue there. Live references crossing an engine allocation, callback or pause become root slots updated by the collector. Reacquire addresses and invalidate mutable shape and content facts afterward.

In W1 the fast path needs roots for retained distinct names and the input, with temporary roots where calls require them. It needn't allocate a native message per element.

A failed guard executes the engine's actual property operation in source order. Getters, proxies and holes can therefore make requests, throw and mutate the world. Recheck the returned value's expected type. Never restart an already observable getter. The proof describes the values actually observed, without assuming an array snapshot across calls.

In the other direction, native code calling TypeScript passes existing JS identities directly. An exclusively owned native record can be created in its final JS representation from the outset. Arbitrary preexisting native records require materialization. Ordinary mutable JS objects cannot universally alias native storage while retaining both systems' semantics.

W1 must allocate its new result objects. Non-integer slot stores may also allocate boxes. The attainable win is one call, no input serialization, no string transcoding and one construction of each output.

### 6. The eight tensions

1. **Checks.** Remove a check only with checked evidence covering its implementation or an equivalent runtime guard. Otherwise gather failures across safe speculative blocks and replay the first failing block scalarly, before committing writes or effects.

2. **Refusal.** Run any well-formed program using checked operations. Certification is a separate question with three answers, proved, counterexample and unknown. No sound terminating procedure can automatically certify every safe program.

3. **Growth.** High-level authors write `List[T]()` and `append`. Low-level authors supply storage or require zero allocations. The ownership and destruction rules stay identical.

4. **Cycles.** A graph owns its pool. Edges are keys. An engine implementing its own collector owns a region and defines the interpretation of offsets inside it.

5. **Clang.** Let it optimize freely. Validate the linked result against the step semantics. Where that fails, select a previously proved implementation template or report the coverage gap and measured cost.

6. **Threads.** Model communications as requests and prove over possible schedules. Private work remains sequential. Relaxed atomics and general shared-memory races are outside the initial certified language.

7. **JavaScript.** Borrow a guarded representation until an invalidating operation. Keep identity through roots. The host's compliance with its specified operations remains an explicit assumption.

8. **Size.** A new domain contributes definitions and lemmas to the same semantics. It doesn't get its own verifier, proof format or command suite.

### 7. Scope and size

I'd omit lifetime syntax, implicit shared ownership, unrestricted metaprogramming, a second specification language, a custom SMT solver, a general automatic parallelizer and five initial machine targets.

Use specialized native containers, direct calls, cached per-function compilation and cheap checked machine templates for edits. Run Clang optimization and proof work independently. Aim for 100 ms warm edit-to-run.

My guess is **65,000–90,000 new lines**, including proof infrastructure and core library proofs, excluding Lean, Clang, the engine and existing ISA models. Full concurrency and runtime proofs are the largest uncertainty. Six targets could easily exceed P's size.

I would give up the unconditional performance floor. Neither a compiler nor a proof system can guarantee it for arbitrary programs. Require measured comparisons against equivalent optimized Rust and report every fallback affecting a hot path.

### 8. The weakest assumption

That a small library of reusable loop proofs covers the machine code responsible for most performance.

**One-day kill test.** Take the eight existing slow kernels. Permit only full-block loads, lane maps, first-match, reductions, guarded stores and scalar tails. Hand-select the best implementations expressible that way. Grant all their proofs for free. Time them against the best equivalent Rust on the same inputs, including short and misaligned inputs.

If even this optimistic experiment leaves **two of eight kernels over 1.25× Rust's time**, with paired uncertainty excluding that threshold, abandon the small-library performance strategy. Actual proof restrictions will only make it harder.

### A second design worth trying

**Only the library may introduce a back edge.** Authors supply functions to a fixed set of proved traversals, including a state-machine driver for interpreters and servers. Every traversal comes with proved machine schedules. Compilation selects and composes them.

W2 becomes the following entire program.

```
fn find(b:&[u8]) -> size
    return first(b,x=>x==34 or x==92 or x<32,b.len)

use schedule(find) = blocks(16)
use instruction(find,x<32) on arm64 = cmhi.16b(32,x)
```

Here `first` owns the traversal, early exit, tail and proof. The instruction selector materializes the broadcast constant.

This should win on proof effort, build speed and tokens. It loses when an efficient algorithm requires a traversal the library hasn't anticipated. The danger is an ever-growing vocabulary of traversals. I'd choose the first design and use this technique for its standard library.

**Confidence in all six properties:** 0/100 as unconditional guarantees. 25/100 as engineering targets with the qualifications above.

**Most likely engineering failure:** property 4, especially getting full linked-machine proofs of optimized, stateful programs at substantially lower author effort than Rattle.
