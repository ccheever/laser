# A P client calls a linked K supplier

[Research decision](choice.md) · [K caller proof](../caller.md) ·
[LLP 0049.017.014](../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts)

[observed] On December 20 we replaced the counting supplier in a private
detached checkout of P `f70f744f`. No compiler or P source changed.
This is a development replay on a familiar synthetic example. Neither
a blind author trial nor an integrated Ibex3 measurement follows from it.

[observed] The [mixed replay](mixed.md) extends this initial result
to all rejections and more successes. The coverage and checking costs
below describe the original scalar experiment at `77b8531ca`.
The commands now also check the mixed path. An [optional Ultra replay](exchange.md)
checks two blocks against a second machine model.

## What crossed the boundary

P’s `p/packet/entry.lsrp` takes a count and an exclusive mutable view.
The count splits the view into read-only keys and writable bins. A bad
width returns 1. A bad key returns its earliest index plus two. Both
preserve the entire packet. Success returns zero and adds each key’s
multiplicity modulo 2³² to its corresponding bin.

1. [run.py](run.py) reuses P’s own `trial.clipped` emitter and checks
   identical client C across its original, split and hot suppliers.
   [Eleven lines of C](adapter.c) connect this client to the frozen
   [K entry](../tally/calls/tally.lsrk). K reports ABI success separately
   from a 64-bit result in memory. The result is zero, 1 in the upper
   half, or 2 in the upper half with the bad index below. Adding the
   halves works only with that representation contract.
2. [Transfer](Transfer.lean) proves P’s unchanged `O2.Packet` from
   `p/packet/Client.lean` with O2’s original `Core` and `Rules`.
   The proof maps natural cell positions at any valid offset to aligned
   machine addresses and reads back the final physical store. Outside
   indices may share a sentinel. The theorem separately preserves
   physical exterior memory. It re-establishes the client’s observation
   directly. It does **not** derive P’s stronger abstract `Counts` on
   invalid ids or apply its `rollback` theorem to K.
3. [Grant](../tally/Grant.lean) tracks newly prepended four-byte events
   including duplicates. `Published` restricts accesses before the
   report to the private frame and packet. Only successful returns allow
   writes in the bin suffix. It requires both halves of the actual status
   write before any restore reads. The allowed later events are stack
   reads only. On a valid layout the report is disjoint from both input
   and stack. The status slot cannot be read early. The validator’s
   actual history survives through the final return.
4. [Submit.consume](Submit.lean) reasons from a provider’s promised
   observations and actual call result, independently of its algorithm.
   It checks argument order, return address, result slot, conversion,
   frame and continuation. `Delivery.installed` specializes it to the
   linked P entry and K procedures. It covers arbitrary initialized
   contents and prior logs for **0–63 keys, plus every invalid width**.
   It includes the actual read of the returned slot and P’s RET. The
   independent nine-key witness puts the loan seven cells into a store.

[observed] The driver extracts the linked client (18 words including
the unreachable abort call), K wrapper (41), validator (184), updater
(242) and the separate P image’s `add_counts` (11) for the inner
comparison. It replays the actual branch targets with the existing
[call rule](../Direct.lean). Two local register interpretations use the
existing extension point, logical right shift and extended unsigned
32-bit addition. Clang assembled 219 encodings including every admitted
shift. Lean checks decoding, edge values and the operations on this
path. This leaves the underlying ISA interpretation trusted.

[observed] The matched Rust object passed the same client-side call
check. Its first provider instruction was `ands x16,x1,#0xffffffff`.
Clang independently assembled the same word. This interpreter refuses
it. That is missing checker coverage. All native Rust comparisons
passed the oracle.

## What the checks can distinguish

* Substituting only the low status half passes success but returns 4
  instead of 6 on a bad key. Raw 1 projects to the same status as
  2³². Requiring the legal tag and equality to the final slot matters.
* An incorrect argument move changes the result. Clobbering X19 can
  leave the result intact. A branch using absent flags and a nonzero
  ABI result both fail to produce a checked continuation.
* The restored-write example leaves all final values equal. The event
  test still refuses the exterior write. It also refuses an extra copy
  of an earlier illegal read. `Grant.required` rules out an empty
  publication even with preseeded memory, a premature output read and
  a write to bin 1 on rejection. These are model tests. Native calls
  used only the original linked code.

[observed] The linked theorem assumes an initialized, aligned exclusive
packet, disjoint private frames (32 + 96 bytes) and valid return context.
The input ownership grant, clipping and translation, extraction,
loader and ISA definitions are trusted. X19–22, X29, SP and the return
destination are covered. Additional native probes check X19–29 and the
low 64 bits of V8–15 with nonzero sentinels or a real frame pointer,
including unspecified high argument bits. No universal SIMD, NZCV,
full ABI, stack-initialization, interruption, loader or aggregate
execution-cost theorem is claimed. The provider proves ABI zero.
There is no model of abort. Separate execution budgets and exact
wrapper sites remain. The wide validator still needs a continuous
loop proof and the updater’s existing large-input proof assumes
extrema more than three apart. A successful 65-key replay cannot
discharge those obligations.

## Measurements

[observed] Apple M5 Ultra, Darwin Arm64, Apple Clang 21.0.0, Rust
1.99.1, Lean 4.36.0. With the [pinned K kit](../tally/README.md#before-measurement)
we rebuilt the archive from scratch and got the digest in `run.py`.
The final replay checked P’s interface tests, audited 62 Lean dependency
reports and ran 37 guards on the generated file. Cold module compilation
took 58.846 s, linked replay 8.414 s, full run 72.96 s, reported maximum
RSS 567,607,296 bytes. These are development costs from one run.
The original two live and two recorded K placements also passed the
[previous checks](../caller.md).

All seven entries matched an independent Python oracle on 9,477 cases
each, including exhaustive short inputs, bad widths, duplicate keys,
wrap, canaries and first, middle and late failures. 9,317 cases met
the size condition. The remaining 160 are native evidence only.
No production Rust counterpart exists for this synthetic packet.

[observed] [Raw paired times](runs.csv) cover four builds and launches,
one placement and input seed, one warmup and 21 shuffled paired rounds
per shape per launch. The [timer](clock.c) includes reset, dispatch and
consumption of the entire packet. Ranges below are minima and maxima
of the four within-run median time ratios. Lower favors P+K. They
describe dispersion across launches, without inferential claims.

| Keys, bins | P+K / P+matched Rust | P+K / ordered Rust | Initial scalar domain |
| --- | --- | --- | --- |
| 9, 5 | 1.122–1.177 | 1.510–1.626 | yes |
| 63, 17 | 1.035–1.156 | 1.598–1.770 | yes |
| 65, 17 | 0.825–1.058 | 2.081–2.213 | no |
| 1,024, 257 | 1.009–1.022 | 0.976–1.030 | no |
| 4,096, 1 | 0.998–1.008 | 0.064–0.082 | no |
| 4,096, 251, last invalid | 1.003–1.008 | 0.819–0.826 | no |

The `grouped` label means 65 uniformly sampled keys. The two P bridges
use identical C and the same algorithm, with [Rust](../tally/matched.rs)
free to inline its internal helper. Other Rust controls expose their
own ABI. The apparent large one-bin gain almost disappears with the
matched algorithm. Even the duplicate Rust symbol produced marginal
medians of 51.85 and 66.16 ns on the first 65-key run. Pairing reduces
that effect. Timing excludes construction and cannot isolate kernel
cost. Physical caller buffers use two arrays of 4 × (keys + bins)
bytes each. The bridge and matched dylibs occupied 33,536 and 33,472
bytes respectively, including file overhead. No standalone kernel RSS
or application parity determination follows.

[observed] Separately, P inferred `inside + 2 * u64(k) <= i` and a
decreasing rank for its unchanged two-state writer in 1.16 s. Rechecking
the resulting source and 67,865 native customer calls passed. Its finite
writer rule does not describe the packet’s indexed read-modify-write,
register convention or ownership transfer. Those proofs were manual.

[observed] A final clean replay of the commands below, separate from
these four runs, regenerated the same bridge dylib. It passed the
same audits, guards and native cases. Module and link checks took
105.152 and 13.460 s. The paired ratios against P+Rust were 1.110
and 1.113 at 9 and 63 keys. Machine load was uncontrolled.

## Review and disposition

[observed] Independent design reviews of the same initial evidence
([Astra](../../../../llp/reviews/0049-direction267.astra.md),
[Fable](../../../../llp/reviews/0049-direction267.fable.md),
[Neon](../../../../llp/reviews/0049-direction267.neon.md)) proposed
35/40/25, 30/45/25 and 30/30/40 respectively. All challenged the
large-input gains. A suggestion that the synthetic Rust baseline was
shipping is incorrect. A second round
([Astra](../../../../llp/reviews/0049-recheck267.astra.md),
[Fable](../../../../llp/reviews/0049-recheck267.fable.md),
[Neon](../../../../llp/reviews/0049-recheck267.neon.md)) prompted
the explicit final-status equality, trace connection, alignment and
Rust instruction check. Independent code review
([Astra](../../../../llp/reviews/0049-access267.astra.md),
[Neon](../../../../llp/reviews/0049-access267.neon.md)) led to the
publication rule, rejection-specific writes, high argument bits,
arithmetic and branch tests. Reviews predate those repairs.

[inferred] Keep the reusable call and publication obligations and
the differential replay. Revise the manually selected sites, partial
ABI and coverage before claiming a transferable implementation system.
Withdraw any inference of a K speed advantage or automatic discovery
for this boundary. P’s `submit` only reorders and forwards. It does
not satisfy the independent stateful customer test.

## Reproduce

Use a disposable P clone with history containing O2 and O4 bootstrap
objects. Set `P_REPO` to that local repository and `KIT` to the
frozen K tool directory. Run from this directory with the toolchains
above. The driver refuses a changed K archive. A different link must
pass fresh checks. Use a clean checkout and trusted local tools.

```sh
scratch=$(mktemp -d)
git clone --shared --no-checkout "$P_REPO" "$scratch/p"
(
  cd "$scratch/p" || exit 1
  git sparse-checkout set p llp rules
  git checkout --detach f70f744f5ac97aabab28d84039debb39e8242b23
  env -u CARGO_TARGET_DIR python3 -B p/bootstrap.py
  python3 -B p/laser.py prove p/discovery/examples/ends.json p/research/discovery/ends.lsrp -o "$scratch/ends.lsrp"
  python3 -B p/laser.py prove p/discovery/examples/ends.json "$scratch/ends.lsrp" --strategy given
  python3 -B p/discovery/customer/check.py ends="$scratch/ends.lsrp"
)
mkdir "$scratch/k"
LASER_LEAN_CHECK="$KIT/laser-lean-check" LASER_CACHE_DIR="$scratch/cache" \
  "$KIT/laser" build ../tally/calls/tally.lsrk --release --lean --json \
  --emit-abi "$scratch/k/calls-out" --static-lib "$scratch/k/calls.a"
python3 -B run.py "$scratch/p" "$scratch/k" "$scratch/new.csv"
python3 -B summary.py "$scratch/new.csv"
python3 -B summary.py
```

For the original four-run table, pass all four fresh CSV paths to
[summary.py](summary.py) in order and redirect to a new file. Without
arguments the script reads the archived table.
