# Can the reader consume the worker's storage directly?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Direction](../choice.md) · [Staged supplier](../induction/README.md) · [Retained owner](../retained/README.md)

**Baseline at `337bea466`.** This report records the original two
callers. The same command now checks the [expanded experiment](../routing/README.md)
with four callers, a second calling convention and an additional
outer caller. Use that report for current image and proof counts.

[observed] **Yes, under a host grant for both regions.** The retained
Ibex3 producer already writes into its own final allocation. This trial
adds a reader that can address either part directly. P's existing
settlement decision accepts the new supplier. The original copy loops
remain useful when a caller needs a distinct allocation, partial
progress or a retry. No compiler or production selection changed.

## What the programmer controls

[observed] [Portable K](fetch.lsrk) calls [peek](../retained/peek.lsrk)
on one slice. The two [machine](fetch.lsrm) [definitions](extra.lsrm)
place the slices in `x0/w1` and `x2/w3`, the names in `x4/x5`,
the index in `w6` and the reply in `x7`. One subtraction produces
both the comparison and the second index. Three conditional selects,
three register moves and a tail branch finish the caller. No lengths
are added. The two declarations differ by `x9`, needed for the
[second helper](../retained/unfolded.lsrm). The frozen K composition
query rejects omitting it. The host still uses the platform ABI.

[observed] [The build](replay.py) assembles the caller words from K's
query and leaves the single declared branch for the linker. It checks
the linked graph again, compares the code to the executable text
through a separate reader, recomputes the displacement and exports
the actual sites to Lean. The branches moved +4 and −92 bytes from
the branch instruction. We also compared all 20 words of the linked
portable control against its object. The four portable source checks
passed. Only the two authored callers have the new CPU proof.

## What the proofs connect

1. [The direct supplier](InPlacePolicy.lean) relates two active
   regions to one Ultra worker exit at the original addresses.
   `observed` recovers the two arrays from CPU bytes. `supplier`
   satisfies the same [pre-decision contract](../induction/SupplyISA.lean)
   as staging. An incomplete or wrong-count proposal leaves the slot
   unchanged, even with no memory grant. Completion itself comes
   from the host. `publication` uses the existing worker theorem, P
   policy and Ultra verdict for the second function of a two-function
   request.
2. [The caller proof](SplitTail.lean) transfers control to an
   independently placed procedure. [The read law](SplitRead.lean)
   reduces the answer to indexing one logical list of words. It
   covers unequal lengths, arbitrary upper register halves and
   representable `u32` indices. A failed guard needs no payload
   permission. The result slot must be writable. The return keeps
   the stack, link, preserved registers, loaded code and every byte
   outside the eight-byte reply. These are final-state and execution
   claims under the external Arm64 model. They do not count repeated
   valid reads.
3. [PageRead](PageRead.lean) and [InPlaceLoan](InPlaceLoan.lean)
   consume the physical grants, name membership and snapshot at the
   original table entry. A matching number by itself cannot supply
   that evidence. Both regions survive the reply write. The layout
   can vary in size, order and distance. Each region fits a `u32`
   length. If the combined length exceeds the index domain, its
   excess words cannot be requested through this ABI.
4. [One closed layout](InPlaceLayout.lean) installs both caller and
   helper pairs in the same modeled memory. The worker example has
   one row, two 32-byte regions at 24576 and 28672 and a separate
   reply at 40000. [SharedPages](SharedPages.lean) uses the acquisition
   history after replacement, release of one name and destruction of
   the slot. [Three calls](InPlaceSteps.lean) read the first region,
   refuse the retired name, then read the second. Each starts with
   exactly the previous memory. The host supplies fresh arguments.
5. [Controls](SplitProbes.lean) exercise both placements, unequal,
   empty and reversed slices, dirty high halves, missing permission
   and edits to register selection, width and linking. A branch with
   link can store the right result while losing the return address.
   Replacing the forward branch with a NOP gives the same result at
   that placement. A separate theorem rejects it as the demanded
   instruction. Changed words run only in the interpreter.

## What remains outside the proof

[observed] The worker theorem concerns Ultra's reference executable.
The linked decision leaf uses Ultra's separate model. O2 and the
external Arm64 semantics cover K's linked caller and reader. The host
connects these three models. It supplies initialized bytes, mapping,
disjointness, ownership to address correspondence, pin issuance and
lifetime, ABI setup and serialization. The proof does not verify
the Rust host, the worker in the combined executable, the portable
control's machine semantics or the entire process. P contributes
a settlement model. Its discovery engine did not generate these proofs.
K correctly leaves the queried entries unapproved for ordinary builds.

[observed] The [native tests](split.rs) ran both Ultra and matched
Rust through the same publication host. Mini React Runtime supplied
66 functions and 243,712 result bytes. Sloppy React Dashboard supplied
47 functions and 200,512 bytes. For each producer the generated
control and both K callers agreed with the captured Rust answers.
The original one-pin path checks both slice orders on the same
allocation. It exercises the first half before and during a possible
replacement and the second after close.

[observed] A separate layout control publishes the same result into
two independently retained allocations. It uses an unequal prefix
and suffix, in both orders, and checks both original addresses and
all words before replacement, between two synchronized replacements
and after both slots close. The extra solve and the host-issued
composite name belong to this control alone. The formal history
covers one retained snapshot. No two-owner or thread-safety proof
follows from the test.

[observed] The combined clean replay passed all 21 new axiom audits
and seven interpreter guard groups. It took 168.25 seconds wall time,
including 10.906 seconds for the new proofs and probes. Darwin
`time -l` reported 1,156,775,936 bytes maximum resident set size including
build tools. This is one build observation, with other work active.
This includes startup and fixture loading. It does not measure
runtime parity, combined process memory or edit latency. The previous
reader replay also passed without the optional caller.

| Artifact | SHA-256 in that run |
| --- | --- |
| Reader executable before and after native checks | `4d2efd1a24b6fe1c8ff25459278730a76b1f6a59d26833ffd1bc2a3865ddd6a3` |
| Separate worker proof image | `8aa42469dcb473e21afecdfeb81899a4f13bacada242d8f9463e0e8bdba036e0` |

## Assessment and reproduction

[inferred] **Keep the direct supplier and the reusable tail-call
proof. Revise how the physical grant is obtained.** The extra
instructions and proof effort could outweigh the convenience for a
single call. The direct path makes no K staging copy. The existing
one-pin path already retained the worker allocation. No timing
comparison or further storage saving follows. Compare an inlined
reader, two callable readers and equivalently optimized Rust with
the same pin lifetime, validation, layout and access sequence. Include
shipping Rust, refusal paths, first touch and peak memory. Keep Rust
in production.

[observed] Astra and Neon reviewed the [first](../../../../../llp/reviews/0049-direct275.astra.md)
[version](../../../../../llp/reviews/0049-direct275.neon.md) and the
[ownership](../../../../../llp/reviews/0049-loan275.astra.md)
[revision](../../../../../llp/reviews/0049-loan275.neon.md). Their
objections prompted the history-dependent reader proof, list law,
explicit conventions, structural NOP rejection, separate allocations,
synchronized reads and consecutive-call example. The [last Astra](../../../../../llp/reviews/0049-held275.astra.md)
and [Neon](../../../../../llp/reviews/0049-held275.neon.md) checks
required a fresh combined replay. We added a maximum-index case,
a reply-overlap rejection and a native control using two allocations
with distinct data. The fresh-name test establishes a mismatch only.

Follow the [fixture instructions](../cells/README.md#reproduce)
through creation of the bundle. Use the same repositories, paths,
Lean 4.36.0, frozen K and checker as the [induction trial](../induction/README.md).
The driver uses a private temporary directory and committed inputs.
Run here on Darwin Arm64.

```sh
/usr/bin/time -l python3 -Bu replay.py "$KIT/laser" "$P" "$U" "$work/bundle" "$O2" "$MODEL"
```
