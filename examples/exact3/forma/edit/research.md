# Edit study

## Ownership and cost

The four files use the lead's production join. Source bytes
stay borrowed. Each call creates a K arena of physical lines, a hash
index for targets and a separate store for inserted or rewritten bytes.
The linked list keeps original positions stable. A sibling link tracks
the children of a declaration across insertions. Rust sorts batch
targets bottom-up. K can process them in input order after it has
decided whether additions may precede writes. A new first child can
change the indentation of a later addition, so the mixed path checks
that dependency. An overwritten dial is parsed before the next write.

Byte indices, line IDs and list lengths are u32. The result loan uses
u64 words for progress and byte totals. The group uses the lead's
vendored base 006 UTF-8, whitespace and decimal helpers. Local helpers
replace Rust's hash maps, sets, ASCII comparison, condition membership
and line splices. No other crate, JSON decoder or platform math is
needed inside the four edit modules. The shared declarations appear
once. Sibling record imports cannot remove the join for the private
grammar helpers and the single ABI.

K verifies field limits, controls the run length, chooses diagnostics
and generates each Restore. Undo preserves the difference between an
empty document and one empty line, even when both render identically.
The operation loan is immutable. The caller can discard a speculative
result, grow scratch and retry without changing the input. Rust retains
ownership of the borrowed API representations, backing storage and
calls to other groups. A rename requests both folding projections.
The checker supplies its typed values. K compares the shape, ordered
payloads and icons, with equal signed zeros and unequal NaNs.

Each segment reparses the current text and validates the packet.
Large homogeneous batches share a parse. Long runs of ineligible
operations can repeatedly scan the same bytes. The harness also
allocates fresh scratch for every segment. These costs warrant a
separate integrated profile before a shipping decision.

## Evidence and misses

The [harvest](oracle/harvest.rs) calls the pinned API on copies of all
20 edit, 8 parameter and 19 sweep cases. It adds field boundaries,
CRLF, missing and duplicate targets, conflicting spellings, failed
restores, written kinds and 32 operation sequences from seed 1773.
The three-arm replay compares the 299 [binary packets](oracle/edit.txt)
stored as hex. The [native transcript](oracle/native.txt) records 47
case markers and 87 length and FNV-1a digest pairs for larger or
cross-provider results, including whole plans and multi-step inverses.
A digest is weaker than comparing every byte. The original Rust suites
also assert the public results with their unchanged tests. Private
role and metadata reference helpers are copied only for harvesting.
The integrated editor has no stock implementations of those helpers.

The first named mutation that changed the delimiter before an explicit
kind survived. Adding a written kind and a six-space first child exposed
it. The independent sample exposed a second issue in the tests. A
single hash bucket exercises collisions but hides errors in bucket
choice. The replay now repeats every declaration lookup at widths one
and seven. Extra private probes cover malformed offsets, one-use
condition matches, blank block gaps, retry, short loans and reversed
publication. An identical schema name on system and non-system rows
must share one key even though the selected row can differ.

A large validator with several loops failed the Lean cutpoint check.
Splitting the loops by variant allowed certification. Explicit edit
annotations are required on each mutable slice. Selecting an immutable
prefix after computing its length worked for a retry test that could
not rebind a slice. The macOS linker rejected the SDK 27 TAPI files;
see the audit section below for how check.sh now chooses a linker.
Generated bindings compile in a separate rlib for the benchmark so the
stock crate retains its unsafe-code restriction.

## Role lookup baseline

[Five interleaved samples](baseline.json) use the optimized stock
role_key and the generated K ABI. Each timed pass performs 600,000
lookups, converts successful IDs to owned spellings and hashes the
answers. Both tables are built before timing. Each process checks
all twelve queries against the opposite implementation. The repeated
Rust control and both measured arms returned the same checksum.

| Arm | Median ms | Range ms | Peak RSS range in bytes |
| --- | ---: | ---: | ---: |
| Rust | 23.32 | 16.06–35.99 | 2,048,000 |
| K | 16.72 | 12.23–25.68 | 1,998,848–2,015,232 |
| Rust control | 22.55 | 18.25–37.85 | 2,048,000–2,064,384 |

K was faster in four pairs and slower in one. The wide spread of the
control on the shared host limits inference. These are whole-process
RSS measurements. The benchmark excludes building the packets and
editing or checking a document. It establishes no end-to-end speedup.

## Earlier combined gate (before the audit preparation)

[The joined run](evidence.json) assembled core, values, color, check
and edit. Both native64 and wasm32 verified 704 functions, with 4,618
approved sites and 4,291 residual runtime checks on each target.
All 21 tests passed on optimized native, ASan plus UBSan, Pilot and
Node Wasm. Pilot exhausted no fuel. The focused mutation replay
rejected all 29 [named faults](oracle/mutations.tsv) on each of the
three compiler arms. A separate [kmutate run](oracle/mutation-audit.tsv)
selected eight faults per production module with seed 1. It rejected
79 of 80. The [remaining change](mutation-survivors.tsv) visits an
empty final word, writes zero bytes and exits. No trial timed out.

The locked Rust runs matched with 28 source files bypassed, including
the four assigned here. Stock and integrated each passed 279 Forma
tests, 205 contract-lower tests and three normally ignored operand
tests run explicitly. Both runs reproduced the same captured transcript.
The group reached rung 3 on 2,200 source and 2,110 test lines. The
public folding pipeline remains with the sibling group. The crate-wide
flag in the group evidence stays false until the lead settles the
other groups.

## Audit preparation, compiler 9d7587d8 (2026-12-15)

This pass reran everything on compiler 9d7587d8 with Rust 1.100.1 and
widened the evidence where an auditor would look. It found six K
defects that the earlier 299 vectors and 47 replayed cases missed. All
six are fixed and each now has Rust-answered vectors:

- A single edit whose result ends in a blank row produced an inverse
  that lost that row (`keep_blank`, document.lsrk).
- `when` with no conditions was written without its separating space
  (params.lsrk).
- Sizes past 2^32 reached the ABI narrowed. K now refuses them with
  `the edit exceeds the 32-bit storage limit` before any slice is
  built (loans.lsrk `forma_edit_size`); the adapter calls it for every
  length and never narrows with `as`.
- `batch::mixed` returned an accepted prefix where Rust declines the
  whole list when a later operation is refused (batch.lsrk).
- `batch::mixed` accepted an added token with a bare `when` that Rust
  declines (batch.lsrk `forma_edit_bare_when`).
- `batch::added` refused a list containing a restore, because K applied
  the public restore gate to the private batch modes. Rust's batch
  functions have no gate (edit.lsrk).

The first two came from the adapter probe (`./check.sh probe`), which
builds the stock crate example against the K adapter and compares one
million generated inputs per entry. The two `mixed` defects failed
two chunks of the new seeded batch vectors, and the probe then found
the `added` gate. The size refusal came from reading
every `as` in the adapter (STEER step 6). The R9 bypass list (18
entries) confirms each probe entry fails when its K call is skipped.

The kmutate audit (40 faults per implementation file, seed 1) first
accepted 62 of 400 faults. Most were refusal branches no vector
reached: short output loans, malformed role tables, malformed packets,
job arguments and long ambiguity messages. The harvest now writes
Rust-answered rows for role-table lookups, every malformed field of
every operation kind, checked mode-0 batches, stepped edits on
targeted designs and ambiguity messages long enough to be cut, and
the replay has K tests for the conditions only the adapter can create.
The final audit seeded 400 faults (40 per file) and refused 384. Each
of the 16 it accepted has a reason in
[mutation-survivors.tsv](mutation-survivors.tsv): two run only when
the allocator fails; four differ only on inputs Rust's grammar never
produces (an empty source, the name `dial:`, uneven params indents, a
non-ASCII cut point); seven compute the same result because a later
check or the data itself already decides it; two are unreachable
defences; and one changes text that the host's rename comparison
refuses before publication. Three more reasons cover
survivors of an earlier sample: kmutate's sample moves when the replay
changes, so the audit checks only that every survivor of the run has a
reason and that every reason still names its line. Two audits along the
way found survivors that were real gaps rather than equivalents:
single-step retry, list counts that end the packet, mixed runs whose
order decides a `when` indent, pair lists a rename must requote, and the
1,024-byte message limit. Each now has a vector or test.

Two compiler limits cost time; both are in BLOCKERS.md. `laser run
--release` (the mutation command) refused a replay loop that `laser
test` accepted, with a Lean cutpoint failure, until the loop moved into
a function taking its storage as `edit` slices. On this Mac, LLD 21
cannot read SDK 27's TAPI stubs and a Homebrew clang config file pins
that SDK, so check.sh tests a one-line sanitizer link and falls back to
the Xcode clang with the system linker; the choice is recorded in
`evidence.json` as `native_cc`.

What the replay cannot decide stays with Rust and is compared only at
rung 3: the rename's typed comparison (request 5) and the final check
(request 6) are host calls. A replay row whose Rust answer is a text
passed both, so its text is compared; a refusal that came from either
is not replayed. Rust's ambiguity message is cut at a character
boundary, but token names are ASCII identifiers, so no reachable
message has a multibyte character at the cut and K's backoff loop is
never taken on a Rust input.

## Final gate (compiler 91ed8193, after merging port/exact3)

[The joined run](evidence.json) assembled core, values, color, check,
folding and edit: 770 functions verified with Lean on native64 and on
wasm32, 5,075 approved sites and 4,654 residual checks on each. The
replay of 301 edit packets, 3,540 guard rows and 87 native digests ran
as 178 tests on optimized native, ASan plus UBSan, Pilot and Node Wasm,
all passing with no fuel exhausted; 36 named faults were refused on
each arm. Stock and integrated Rust (30 files bypassed) passed 279
exact-forma and 205 contract-lower tests plus 3 full-width operand
tests. The probe refused all 18 bypasses and matched one million
generated inputs per entry (two million for each batch entry). The
same check passed from `git archive HEAD` under `env -i` with only
`$KPORT/env.sh`, and wrote identical evidence. Not run: Linux x86-64.

## Audit response, compiler 3214567e (2026-12-15)

[observed] After AUDIT.md (verdict VERIFIED WITH GAPS) the edit K grew
an eleventh file, `wide.lsrk`, which takes names and values in parts so
that `role_key`, `token_index`, `EditNames::resolve`, `Declaration::set`
and `meta_word` answer for fields of any length. The probe compares
those five (and a quoted `meta_word` of 2^31+1 quotes) with Rust on
fields of 2^32+3 bytes on every run, and they agree. Refusal messages
longer than 1024 bytes are now cut in K the way Rust's `bounded_words`
cuts them (960 bytes at a character boundary, then
`… (N bytes in all)`), with the total counted as a `u64`.

The audit's two surviving mutants (parentheses inside single quotes;
a bare `\r` first line) now fail 2 and 1 replay tests. A full kmutate
sweep of all eleven files on this compiler seeded 440 faults and
refused 420; every survivor has a reason in `mutation-survivors.tsv`.
Two exploratory sweeps before it found five real gaps (listed in
`AUDIT-RESPONSE.md`), including two missing length bounds in the new
in-parts exports, which a replay test caught once written.

[observed] The full check passed in 44 min 34 s ([evidence](evidence.json)):
788 functions verified with Lean on each target, 5,178 approved and
4,720 residual; 244 replay tests on three native arms and on wasm32;
both Rust suites unchanged by name against the stock run; every
adapter entry poisoned and every Rust-answer control refused.

Misses and weak evidence:

- [observed] An operation list, source or result of 2^32 bytes or more
  still cannot reach K, because a K slice length is a `u32`. K refuses
  where Rust answers; edit.rs is `partial` for that reason alone
  (BLOCKERS.md, update 7 section).
- [observed] `role_key` and `token_index` now make at least two K
  calls (one per part, one to finish) where they made one, and the
  adapter fills a state row of one byte per role first. I did not
  remeasure, so the role lookup baseline above predates this change
  and may now favour Rust by more.
- [observed] Authoring friction: a window-returning helper needs the
  `project` form the LSR1002 message names, but the parser rejects that
  form; slice variables cannot be rebound (LSR1013). Both cost helper
  functions rather than correctness.
