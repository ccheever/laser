# Can K read a verified producer's result after the owner changes?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Direction](../choice.md) · [Earlier layout](../inplace/README.md) · [Register checks](../routing/README.md)

[observed] **Yes under a host contract.** The new proof follows one
function in a checked Ibex3 module. Ultra produces two arrays. P's
settlement rule decides which result is visible. A live acquisition
can use K's linked caller and two tail transfers to read either array,
even after a second publication replaces the root and the slot closes.
A request using the released name receives a refusal. The proof connects these
claims through data and ownership. It leaves gaps in the execution
of the intervening Rust host.

## What has to agree

| Boundary | Evidence in this run | Premises and limits |
| --- | --- | --- |
| Producer to caller | Ultra's `Trial.guaranteed` reaches the linked return and Rust's move of the count to `x19`. `Handoff.replay` gives the same offer and byte view for either accepted evaluator. | Nonempty preflight, bounded layout and synthetic machine entry. Ultra models whole cells. Its memory lacks byte permissions and faults. |
| Count and both regions to settlement | [Send](HandoffSend.lean) instantiates the occurrence in a decoded module. It derives the submitted count and staged arrays from the returned state. It proves the first commit, a lost reply and the duplicate rule. | First ticket, empty slot, exact budget, checked candidate. The host supplies the ticket, module and four gate predicates. |
| Publication to reader | [View](HandoffView.lean) derives two readable regions of `32*n` bytes each, a private writable reply, the exact bytes and executable text. [Run](HandoffRun.lean) proves that unrelated writes between producer and publication preserve this view. | Host must preserve both ranges. The gate proof ends at branch targets. The memory conversion constructs an O2 view at modeled addresses. It grants no authority over arbitrary Rust pointers. |
| Owner to acquisition | [Names](HandoffNames.lean) proves that a surviving acquisition still names the original allocation under any legal history. A simultaneous second allocation with identical contents at a different placement cannot use that name. | The host fixes placements by lifetime. A name cannot prove that map correct, prevent overlapping assignments or detect physical reuse at the same address. |
| Acquisition to reply | [Read](HandoffRead.lean) derives the two-region loan and applies the linked K relay, fork and expanded helper in the [external Arm64 model](../induction/README.md#what-the-proof-checks). `equalReads` uses the exact memory after each call. A read, a stale request and a repeat yield equal outer replies and a refusal in between. | The host supplies each new call's register arguments. The theorem covers all 32-bit indices including out-of-range cases. The index may produce two equal refusals. |

[observed] `joined` starts at successful preflight. `highBit` closes
its premises on a concrete instruction reading register 255.
`cross` takes a gate state with the matching flags and preserved
ranges. It reaches the linked commit branch, carries the byte view
through that branch, then allows any surviving acquisition under
the placement contract. The named history begins at first publication.
The proof treats the duplicate decision separately. It leaves the
Rust instructions between sites, the acquisition implementation and
the execution of a commit continuation unchecked.
Changing a continuation outside the checked intervals can escape
the instruction checks. There is no single uninterrupted execution
theorem and no new production entry.

[observed] The [positive example](HandoffHits.lean) uses the verified
bytes of the second occurrence in the two-function example. For
register 255, the last word of the incoming set is `0x80000000`.
The corresponding live-across word is zero. Each call sequence
returns the exact non-sentinel value twice with a stale refusal
in between. These are modeled executions from the actual linked
reader instructions. A changed byte in the second region implies a
different byte view. The test includes a concrete change at offset
zero in that region.

## Executable checks

[observed] [Replay](replay.py) uses private archives. It pins O Ultra
at `8b24fe5db` and imports the original P settlement definition at
`61f198f2`. The frozen K, checker, O2 and Arm64 pins come from the
[previous build](../routing/README.md). No sibling checkout changes.
The [adapter](relocate.py) finds the single producer call and the
single commit-first publication call. It specializes [the latter
proof](Publish.lean.in) and rebinds the original proof locations
before compiling any of them. The pin and a digest of the edited
token positions restrict this rewrite to a known template. The
original binder independently compares every word to executable
text, checks complete block coverage and regenerates the proofs.

[observed] Changing the [native driver](../retained/host.rs) to
drop the reply and retry moved all three regions. Each layout
required fresh checks. File-relative instruction intervals exclude
the end address.

| Layout | Publication | Producer call and move | Sweep, producer and gate |
| --- | --- | --- | --- |
| Before the retry test | `c3d4–c3e8` | `c908–c910` | `46838–471c8` |
| With retry | `cb94–cba8` | `d0c8–d0d0` | `472b8–47c48` |
| With divergent and stale retries | `d9c8–d9dc` | `defc–df04` | `480b8–48a48` |

[observed] The 619 words in these intervals form 155 blocks. The
original 551-word reference is rebuilt separately. Its proof alone
cannot cover the final image. K's reader symbols are checked in
that same final executable. The driver compares its full
contents before and after the native run.

[observed] Controls include missing and duplicated symbols, shifted
or overlapping regions, an unrelated literal equal to an old
instruction address, an edited commit target, unaffected data
constants, and a six-digit destination in the translator. The last is a translation test only.
The linked checks exercise a wrong move of the pass count and a
changed decision instruction. The new proofs show that zero passes
with the same bytes go to refusal, a changed byte of the second
region breaks preservation, and a reply on that region is impossible.
The [existing controls](../routing/README.md) still check K register
widths, clobbers, misplaced branches and reader effects.

[observed] The new driver drops the first reply, acquires the current
owner independently and retries the same ticket, passes and bytes
from a fresh buffer. It checks identical owner, allocation address,
ticket and generation. On the final one-owner path it reads every
index before replacement and after replacement, release and close.
The conflict test changes a positive count within budget,
then tries a single changed payload bit with the original count.
The real validator rejects that changed payload. This alone cannot
isolate the gate's equality test. After committing the same bytes
under the next ticket it retries all three old offers. Each must fail without
changing owner, generation, address, count or contents. The two-allocation
control still runs separately. The native checks compare Ultra
and matched Rust producers against pinned Ibex3 results. Both share
the Ultra gate, Rust owner and K readers. Mini React
Runtime has 66 functions and 243,712 answer bytes. Sloppy React
Dashboard has 47 and 200,512. The compiled model preflight checks
3,808 and 3,133 rows respectively. These tests do not instantiate
every hypothesis of the formal theorem for native host states.

[observed] A [second native client](either.rs) checks the distinction.
Its own key accepts either 41 or 42. With the first value installed,
the second is valid but must fail under the same ticket and count.
After issuing another ticket, an identical retry must fail even
before the new commit. The client checks identity, address,
generation, count and contents. It runs in both orders under the
Rust and Ultra decisions. It uses Ultra's original slot implementation.
The replay compares the five gate words directly with the Ibex3
image. This separate executable tests the policy and does not gain
the instruction proof of the Ibex3 caller.

[observed] The first two layouts passed cold runs with 15 and
21 handoff claims audited, respectively. The third adds the four
checks in `HandoffHits`. A cold run at that layout reached all
25 and passed native execution on the same unchanged file. It took
247.32 s including 12.055 s for the handoff proofs. We then strengthened
the return and single-byte witnesses and added the two-answer client.

[observed] The final cold run passed all 25 handoff axiom audits,
the two-answer control and both native workloads. The combined
Ibex3 image had SHA-256
`f50661ec4fd11cb5b5a42f9ae84be2ef4a72fb97d2eebf4f4d1afaaa921ba3b9`
at both word checks and was unchanged after execution. The complete
command took 226.13 s including 7.275 s to rebuild and audit the
handoff modules. Maximum resident set size was 1,175,961,600 bytes.
The hashes identify particular builds. Each rebuild checks its own
image even when the placement stays fixed.

[observed] The fresh legacy replay passed at the original Ultra pin.
It took 189.86 s and reported 1,170,063,360 bytes maximum resident
set size. Darwin `time -l` includes build tools. These single runs
overlapped other work. Maximum RSS is not an aggregate across
processes. The times do not measure edit latency or runtime parity.

## Decision

[inferred] **Keep** the data relation, retry test and lifetime
condition. **Revise** the representation of machine boundaries.
Allow a supplier to describe live bytes, flags, owner identity and
return continuation, then check the connecting code for those
observations. **Withdraw** the idea that equality of a snapshot can
authorize a physical read. Keep the location adapter local to this
trial. The script depends on a particular compiler,
linker and instruction layout. It is too brittle for a common interface.

[observed] This adapter added 662 lines of Lean across six files
including tests, comments and audit commands. The publication template
added 33 more. P's settlement rule, O2's execution rules and the K
compiler stayed fixed. No proof search discovered the mapping.

[observed] [Astra](../../../../../llp/reviews/0049-handoff277.astra.md)
and [Neon](../../../../../llp/reviews/0049-handoff277.neon.md) requested
a real retry, explicit gate premises, comparisons across reads,
and tighter control over proof locations. The [second Astra](../../../../../llp/reviews/0049-carried277.astra.md)
and [Neon](../../../../../llp/reviews/0049-carried277.neon.md) reviews
led to the non-sentinel examples, distinct projections, changed
continuation control, full before and after reads, divergent
retries and checks after a newer commit. [Astra](../../../../../llp/reviews/0049-reads277.astra.md)
and [Neon](../../../../../llp/reviews/0049-reads277.neon.md) spotted the
coupling between validation and equality. We added the two-answer
client, the pending-ticket test, a single-byte example, an unaligned
site rejection and the producer return in the successful-read claim.

[inferred] Keep Rust in production. This checks agreement and gives
no speed comparison. An equivalent Rust test should include inlining,
the same checks, ownership, refusal, retry and read sequence. Compare
batching K reads under one checked loan against callable and inlined
Rust, separately tuned Rust and shipping Rust. Include validation,
FFI, setup, peak live bytes, paired uncertainty and the extra retry
allocation. A per-word call to K may be an expensive choice.

## Reproduction

Use the [same fixtures and tools](../inplace/README.md#assessment-and-reproduction)
on Darwin Arm64. Run from here with `LASER_LEAN_CHECK` set to the
pinned checker. The first command tests this extension. The second
retains the old Ultra pin and the original native test.

```sh
/usr/bin/time -l python3 -Bu replay.py "$KIT/laser" "$P" "$U" "$work/bundle" "$O2" "$MODEL"
/usr/bin/time -l python3 -Bu ../inplace/replay.py "$KIT/laser" "$P" "$U" "$work/bundle" "$O2" "$MODEL"
```
