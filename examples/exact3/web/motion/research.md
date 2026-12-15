# Web motion experiment

The first slice compares node validation with the stock rlib on the eight
test inputs plus boundaries and a seeded generator. The inclusive maximum
mutation failed. Exact binary shifts preserve 53 bits without a signed
conversion. Lean leaves the checked subtraction at run time.

Cargo selected Rust 1.93.1 outside the reference tree and failed with
`error[E0658]: use of unstable library feature atomic_try_update`.
The checker now selects the reference toolchain (1.100.1), consumes all
reported dependency paths and honors release panic=abort. Initial link
attempts reported E0463 and incompatible panic strategies.

All 92 additional codec cases agreed on the three builds. Raw payload
words preserve NaN payloads, signed zero, flag distinctions and exact
event order. The 21 seeded edits failed replay. A bounded private prefix
allows the writer to refuse short destinations without partial output.

The dependency snapshot is copied unchanged from motion (types v1,
math, words, velocity, easing and transitive vendors). It lacks Engine,
transitions, holds, springs and gestures. Local K stand-ins implement
the web subset until those groups land. The type file contains sums
and floats, so use a fixed join under this compiler.

The first native integration ran 11 of 13 successfully. Both gesture
tests failed with InvalidSpec("program") before registration was ported.
The initial pre-gesture laser test returned 0 passed and 1 failed. A raw
word comparison isolated row 275, is_still, got 1 expected 0. Replay had
aliased two live sessions in a single buffer. Harvest now groups traces
by creation order, keeping the process serial cursor between sessions.
The concurrent instance check also runs live through the adapter.

The aggregate trace now passes on all three builds. A separate native
reader compares each response word for diagnostics. A 39-export Wasm
comparison includes the stock cdylib, raw frames, scratch wrap, bad
indices and clearing/preserving events on error. The real consumer
web/tests/motion-gesture-e2e.test.mjs passes with 22 expectations.

Refresh at 4c2a6677 added motion spring sampling, validation and rest
search. The private oscillator is deleted. spring.lsrk now bridges the
four web channels to the unchanged shared implementation. UIKit and
path are vendored but unused. The first pan baseline measured 4.37
times Rust at the paired median, including the repeated slice boundary.
The header, request and reply occupy 3,208 bytes versus 1,784 inline
bytes for Rust Motion. No shipping speed inference follows.

The first local program layout reserved three slots per node. A packed,
growable table now admits the reference program ceiling across nodes.
A migration probe failed at row 278 (BoundsTrap) because a longer DSL
keyword was compared before checking length. Length-first guards fixed it.
An expanded comparison against the earlier module reported m_gp_register_dsl
0 versus 6 for the compound photo declaration. Rebuilding with compound
registration now matches 317 calls including photo pan, timed long press,
sequenced pan, double tap, height drag and detent handoff.

## Current scope

The published exact-motion files at 4c2a6677 were compared byte by
byte. All 38 files match, including the transitive vendor tree. The new
native plain-integer record imports do not cover the shared motion sums,
f64 fields, record arguments or Wasm. oracle/join.py joins the unchanged
types exactly once. session.lsrk implements the ordered table, serial
lookup, set membership and compaction that used BTreeMap and BTreeSet.
No new base helper is needed. The local stand-ins for missing motion
groups are as follows.

| Local file | Responsibility awaiting published K |
|---|---|
| transitions.lsrk | Lowered CSS declaration parser and property coverage, group 08 |
| engine.lsrk | Observed slots, seek, interruption, sampled values, descriptors and frame enumeration, groups 10 and 12 |
| holds.lsrk | Checked single and paired hold lifecycle and tracker history, group 13 |
| gesture.lsrk | Typed sheet, swipe and photo registration, selected DSL clauses, contact routing, thresholds, active holds and detach, groups 14, 15 and 17 |
| recognizers.lsrk | Selected single-contact programs, deadlines, sequence activation, transform pan and release, groups 14, 15 and 17 |

The web-facing operation families all have K entry points. The state and
result paths contain no Rust engine calls. The browser shim lends memory,
converts argument layouts, returns addresses and executes growth requests.
The Rust test facade reconstitutes enums and typed replies. Its global
mutex lends the serial cursor to one session at a time. This does not test
a multithreaded production issuer. The K-backed executable links the
exact-motion crate for input types and their constructors. The test trace
producer builds a scratch copy of the Rust lib with one read-only engine
accessor for private assertions. The original source bodies and tests
are unchanged. Independent stock Cargo, codec and Wasm runs use the
unmodified package itself.

## Evidence and limits

Both builds pass Lean. Each reports 224 functions, 1,385 approved sites
and 1,539 residual sites. A residual check still executes at run time.
The 940 vectors split into 142 node casts, 92 codec calls, 301 session
calls with 34,358 reply words and 405 browser calls with 6,922 returned
buffer words. The 39 browser exports are discovered from the reference.
Pointer results are compared through the published ranges. The dedicated
event and frame views remain distinct. All six three-arm tests passed.
Two are private tests for preflight, retry, serial exhaustion and malformed
output requests. The others consume the four groups of Rust results.

The expanded browser sequence covers invalid coordinates, NaN and
negative edge distances, clock preservation on refusal, single and
multiple taps, pan axes, scroll overrides, relation rollback and bad
registration bounds. An initial m_transitions(23, 999) probe produced
`RuntimeError: unreachable` in the reference. Rust slices the input
directly there. The DSL registration path explicitly checks its length.
The K ABI now slices the latest published text for transitions. A
separate test shrinks a five-byte loan to one byte and requires both
instances to trap on a two-byte read, then discards them. An early
JavaScript probe reported `TypeError: Cannot perform Construct on a
detached ArrayBuffer`. Read memory.buffer after a call that can grow.
The K parsers refuse invalid UTF-8. Rust converts invalid bytes to the
replacement character before parsing. Equivalence for arbitrary malformed
text has not been established.

### Remaining failures

A separate probe of the unfinished dependency demonstrates behavior
outside the passing set. It uses a fresh module for each declaration,
loads UTF-8 through m_in and calls m_gp_register_dsl on node 23.

| Declaration | Rust ID | K ID |
|---|---:|---:|
| `pinch` | 1 | 0 |
| `rotate` | 1 | 0 |
| `tap; pan; exclusive(0, 1)` | 1 | 0 |
| `tap; pan; require-failure(0, 1)` | 1 | 0 |
| `pan; tap; sequence(0, 1, gap=0.1)` | 1 | 0 |

For a two-contact photo, the following code takes a fresh instance's
exports as w. It shows the missing second-contact arbitration.

```js
w.m_observe(7, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0)
w.m_gp_register_photo_transform(7, 0, 0, 1, 4)
const p = w.m_in_f64(1)
new Float64Array(w.memory.buffer, p, 1)[0] = 7
for (const [id, phase, x, t] of [[1,0,40,0], [2,0,80,.01], [2,1,120,.02]]) {
  const status = w.m_gp_pointer(id, phase, x, 20, t, Infinity, Infinity, phase ? 0 : 1)
  console.log(id, phase, x, status, w.m_gp_events())
}
```

```text
Rust 1 0 40 1 0
Rust 2 0 80 1 0
Rust 2 1 120 3 22
K 1 0 40 1 0
K 2 0 80 1 0
K 2 1 120 1 0
```

The stand-in models individual contacts, with limited coexistence and
sequencing. It lacks general combinator arbitration, multi-contact
transform and reorder state, custom companions and the full set of
program transfer and release policies. The codec does cover the
ReorderDrop wire tag. The native adapter projects the supported program
shapes and reports coarse gesture errors. The shared engine and parser
are needed for complete declaration grammar, interruption semantics and
validation outside the exercised lowered cases. For these reasons lib.rs
and abi.rs remain partial. Passing the integrated caller exercises the
listed paths only. It cannot certify every error branch.

## Cost and supplementary observations

The final check.sh bench run used one warmup and 11 paired samples of
20,000 iterations each. K took 4.48 times Rust's elapsed time at the
paired median. The ratio's first and third quartiles were 4.30 and 4.65.
baseline.json records fractional overhead (ratio minus one) and the raw
triples. The Rust control median overhead was −0.15%. This is a shared
machine with concurrent compilation. The static byte counts above
include K call buffers and Rust's inline object only. They exclude code,
stack temporaries, allocator overhead and Wasm growth. The K tracker
rebuilds the value record from the word ring at every call. This and
the slice boundary are candidates for measurement before optimizing.

An exploratory browser stress run seeded with 0x70b53 matched 13,888
calls, including 512 pan contacts with one to 24 samples and 256 hold
starts interleaved with updates, tracking, removal and liveness reads.
These calls are separate from the committed vector totals.

The repository check passed. A whole-branch git diff --check flags
`new blank line at EOF` in the unchanged vendored color files common,
mix, named, syntax, transfer and write. The local diff excluding vendor
passes. The upstream files remain byte identical.

## Artifact inspection

The optimized static library has two undefined symbols according to
`nm --undefined-only`, memcpy and memset. WebAssembly.Module.imports
returns an empty array for the K binary. There are 39 m_ functions.
The K module is 182,754 bytes and the reference is 702,734 bytes.
This size comparison includes the functionality gaps described above.

The two-file record import probe exited 2 with
`public record fields require a fixed-width integer`. Both explicit
targets reported `--target requires a standalone K or Beam source file`
for that probe. The lane blockers file contains the reproducer.

## Integrated checkpoint

The full check refused all 53 seeded edits. The 21 codec changes failed
three-arm replay. The 32 state and boundary changes compiled independently
with Lean and failed Rust comparisons in Wasm. There were no survivors.
The stock suite, trace producer and linked K adapter each ran the same
13 tests. The dependent ran one unmodified test with 22 expectations
against the K module. This supports rung 3 for the exercised paths.
The dependency failures above remain open.

The initial line-count audit using splitlines failed on abi.rs at 533
versus the assigned 534. The brief counts the trailing empty field in
each file. Splitting on newline verifies all four assigned counts and
the 1,831-line total. Implementation and scaffolding sizes use wc -l.
