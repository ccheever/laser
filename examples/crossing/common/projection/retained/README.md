# Can a K reader keep using one published result?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Direction](../choice.md) · [Previous transfer by copy](../cells/README.md) · [Independent Arm64 proof](../installed/README.md)

[observed] **Yes, given a host that ties each acquisition to live storage.**
In one executable, either O Ultra or matched Rust filled a private
allocation. Ultra's host published it. Two readers acquired it separately.
One read the first half, a writer installed another result, the first
acquisition was released and the slot was destroyed. The surviving reader
rejected the retired number and read the second half of the original
result at the original address. Three linked implementations agreed with
the pinned Ibex3 answers throughout.

[inferred] A client needs both the value it may observe and permission
to observe it at that time. A positive reference count tells us the
allocation survives. It cannot distinguish the two acquisitions.

## What the proofs connect

[observed] We pinned `laser-o-ultra` at `e31e75f6` and used its
`ultra/ibex/wire/observe/reuse/owned` sources. Its `Trace.lean` projects
a history onto P's `p/checkpoint/buffers/Settlement.lean` at `61f198f2`.
Ultra's `Owned.reader` ties a retained allocation to the original
accepted generation, pass budget, equal halves and checked frame.
An independent [K client](Across.lean) adds four steps.

1. [Pins](Pins.lean) gives a fresh 64-bit name to each acquisition.
   Each name occurs at most once across all allocations. Release erases
   exactly one name. A copied number cannot reacquire storage. The
   reference count can include holders that predate this issuer.
   Forget the names and the actions are Ultra's original operations.
2. `Across.continuity` starts with a particular live acquisition. Any
   modeled sequence of acquisitions, releases, replacements and closes
   that does not retire it preserves the right to read the same result.
   The two calls may choose different indices, result cells, return
   addresses, unrelated registers and memory. Both use the same mapping
   from allocation lifetimes to physical addresses. `Across.across`
   instantiates the two-reader schedule and checks the stale request.
3. [AccessAt](AccessAt.lean) maps a live name and stored pair to a
   byte address and length. A matching, in-range request reads exactly
   four bytes at the indexed address. A rejected request reads no
   payload and returns 2³². Both paths write just the eight-byte reply,
   return ABI success to the supplied link register and preserve the
   other declared registers. `stale` rules out a released name against
   any later live binding, even on the same allocation.
4. [Implements](IndexRead.lean) is the contract the caller uses. It
   has no block addresses or prescribed branch order. The [proof
   template](Readers.lean.in) instantiates it with the words and entry
   addresses of the three actual linked procedures in the [host](host.rs).
   All use K's existing [interpreter](../../Route.lean) and [byte
   accesses](../cells/Octets.lean). No compiler changed.

| Entry | Arm64 words | Implementation choice |
| --- | ---: | --- |
| [Portable K](peek.lsrk) via C and Clang | 10 | Preload the refusal value and share the return |
| [Indexed](indexed.lsrm) | 13 | One scaled indexed load and distinct exits |
| [Unfolded](unfolded.lsrm) | 14 | Compute the address in x9, then read through it |

[observed] The [driver](check.py) matches symbols, text addresses,
file offsets and raw bytes. It obtains the complete portable text from
the single-entry archive. Both authored images also pass K's linked
entry query. Changes to the file offset, address or a word fail the
cross-check. Lean proves that nine edited implementations violate the
contract. The witnesses change the comparison width, read address,
upper bound, zero test, saved register, stored value, refusal value,
status or return target. Equal adjacent data still exposes a wrong
read. The edited words run only in the interpreter.

## What actually ran

[observed] The build retains Ultra's original `Sample`, `Key`,
`producer.rs` and `slot.rs` in a private archive and replaces the
benchmark driver. Ultra's independent checker validates each full
module. The driver compares it with Rust `3b2d0647` and checks every
subsequent candidate against that immutable seed before publication.
Each producer ran all three readers on every 32-bit word. The writer
ran on another thread while the reader repeated the first half. The
join orders the second half after publication. Scheduling can serialize
the concurrent portion.

| Input | Functions | Distinct bytes per reader and producer |
| --- | ---: | ---: |
| Mini React Runtime | 66 | 243,712 |
| Sloppy React Dashboard | 47 | 200,512 |

[observed] Extra cases covered empty views, asymmetric words, equal
zero IDs, differences solely above bit 32, one-past-end, maximum index,
conversion overflow and issuer exhaustion. The host checks index
conversion. The caller theorem takes a 32-bit position. The underlying
instruction theorem permits arbitrary upper register bits.

[observed] In one fresh replay Ultra and the imported proofs took
54.722 s, the K integration proofs 8.362 s and the full run 89.88 s.
The shared executable had SHA-256
`1cb5869a0bd4ae7d6aef648a79c46e4e9c648ffbff05ada69b543bd416136aee`.
The driver rebinds each new image. The 19 axiom audits and 12 interpreter
guards passed. Maximum resident size from macOS `time -l` was
1,162,493,952 bytes including build tools. This is neither aggregate
concurrent memory nor an application measurement.

## What remains trusted

* [observed] The same executable contains Ultra's five-word `u_settle`
  proof target and all three K readers. Ultra verifies the decision on
  host-supplied predicates. The 551-word producer proof rebuilt as a
  dependency concerns a **separate reference executable**. This run
  tests the integrated producers against accepted bytes. No theorem
  covers the compiled Rust caller from publication through release.
* [observed] The issuer is single and never resets. Rust holds a private
  strong reference for each pin. Dropping it releases the reference
  automatically. The name ledger exists only in the proof. A bare
  number cannot construct a pin through this interface. The ABI itself
  cannot validate a forged pointer and live number. A host must supply
  the correct pairing, aligned accessible little-endian memory, immutable
  bytes, separate live allocations and an exclusive reply. These are
  premises at each call. The proof does not establish allocator,
  mutex, reference counting, concurrency or processor semantics.
* [observed] Later replacements in the lifetime proof can be opaque.
  The claim concerns the retained value. P supplies the settlement
  semantics here. Its discovery engine did not infer this adapter.
  K reports both authored entries unproved and unselectable. Research
  checks here do not change production authority.

## Assessment

[observed] [Astra](../../../../../llp/reviews/0049-read272.astra.md)
and [Neon](../../../../../llp/reviews/0049-read272.neon.md) prompted the
per-acquisition proof, portable linked coverage and separate caller
contract. Their [second](../../../../../llp/reviews/0049-pin272.astra.md)
[reviews](../../../../../llp/reviews/0049-pin272.neon.md) led to the
general continuity theorem, typed positions, arbitrary caller state,
object extent check and stronger counterexamples. These reviews preceded
the last changes.

[inferred] **Keep** the named right, byte-level access contract and
direct construction. **Revise** the interface before using it in a hot
loop. A call per word repeats validation. Prove a whole consumption
under one scoped loan, then compare with inlined Rust given the same
freedom. **Drop** mandatory staging. The producer writes directly into
the final vector with `COPY=false`. Pointer equality through publication
and both reads verifies continuity. It alone cannot detect an earlier
copy. Zero filling, validation, retained generations and the seed remain.
No reader speed, memory win or production parity follows. Keep Rust.

## Reproduce

[observed] Apple Arm64, Xcode tools, Python 3, Lean 4.36.0 via elan,
Rust with `nightly-2026-11-14` and the [frozen K
tools](../../tally/README.md#before-measurement). Set `P` and `U` to
repositories containing the pinned P and Ultra objects, `IBEX` to the
Ibex3 repository and `KIT` to the K tool directory. Run here. The
[previous bundle](../cells/README.md#reproduce) also works.

```sh
export PATH="$HOME/.elan/bin:$PATH"
export LASER_LEAN_CHECK="$KIT/laser-lean-check"
work=$(mktemp -d)
git -C "$U" archive e31e75f6 ultra examples/rattle examples/ibex3/bytecode examples/direct | tar -x -C "$work"
python3 -B "$work/ultra/ibex/wire/rattle/bundle.py" --ibex "$IBEX" "$work/bundle"
/usr/bin/time -l python3 -Bu check.py "$KIT/laser" "$P" "$U" "$work/bundle"
```
