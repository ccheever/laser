# Core Text audit response

## Second audit

The review verified the two complete rows at rung 2 with three gaps.
The limit below applies to both rows. The [ledger](coverage.csv) leaves
the other five implementation files partial.

### F1. Clean checkout

The three stale layout copies were shared.lsrk, text/shaper.lsrk and
text/paragraph.lsrk under layout/api. They now match the integration
tree. [check.sh](check.sh) still compares every vendored peer with its
live source and requires a published byte-identical base. It reports
snapshot 007 for base/text.lsrk. A later peer change can require another
refresh. The check never overwrites the checkout to resolve a mismatch.

### F2. Missing observations

[The Rust table recorder](oracle/tables.rs) writes 112 layout and 292
cmap observations. [The ordinary tests](oracle/face_cases.lsrk) add
publication and proof inputs. [The controls](oracle/mutations.py) compile
each changed call path and require its ordinary observation to fail.
[The separate replay](oracle/audit_faults.py) edits each original file
in isolation and checks the name of the first failed test.

| Edit | Evidence on the portable path |
|---|---|
| A1 | Version-zero kern coverage 0, 1, 255, 256, 257 and 512 distinguishes the low byte from the format. |
| A2 | PairPos 1 with coverage 2 and no pair sets refuses 50..40 and 41..40. Equal, ordered and full ranges succeed. |
| A3 | Layout lookup flags distinguish the two exclusion bits in the recorded cases. |
| A4 | PairPos 2 with only row zero compares zero, one and 65535 adjustments. |
| A5 | Two singleton format 12 groups publish space 3 and hyphen 45. The space query also returns 3. |
| A6 | The group from zero through 0xffffffff starting at glyph 0xffffffe5 maps U+001F to 4. Other sums surround zero and the u16 limit. |
| A7 | Class lookup probes the last member and the first outside index. |
| A8 | Format 4 probes a short glyph read and a complete glyph. |
| A9 | Neighbor classification includes U+0482 and excludes U+0483. |
| A10 | With a four-byte zero kern table and following glyph 58177, previous glyphs 64, 44 and 46 fail. Glyph 45 succeeds. The live face comparison also asks with a different previous glyph for every following glyph. |
| A11 | Overhang probes below, at and above -0.001 distinguish the strict comparison. |

### F3. Native lengths

[The regression](oracle/wide.rs) first failed on the unguarded bindings.
All four entry points reported OverflowTrap at 4,294,967,296 bytes.
The pinned Rust parser accepts the all-zero kern table even at that size.
The specified port limit is **4,294,967,295 bytes per table**.
[The binding step](oracle/table_abi.py) calls ct_table_lengths with
64-bit lengths before any generated u32 conversion. Oversized inputs
return false for analysis, publication and mask generation, and 65536
for no glyph. This deliberate refusal differs from Rust outside the
declared domain. Raw compiler output without that step retains its
checked conversion. The compiler and pinned Rust tree are unchanged.

On a 64-bit host the regression checks the last supported length and
the next two lengths, including individual argument positions.
The K replay checks the same limit without allocating multi-gigabyte
buffers. The mixed adapter observes the preflight and the bypass audit
also tries skipping it.

The unchanged library passed the standalone replay. All ten first-round
and eleven second-round edits then failed their named tests. These
controls use the ordinary tests alone. No compiler failure, timeout or
signal counted as an observation.

### Mutation sampling and ownership

On 3214567e the sweeps for certify, tables, cmap, fonts and session
refused 193 of 200 sampled edits. Seven unchanged files retain their
original [hashes and compiler pins](oracle/mutation/pins.tsv). The
declaration file had no candidate edits. In all, 428 of 440 edits
were refused with no timeouts. The twelve surviving rows have
[equivalence explanations](mutation-survivors.tsv). The ledger also
keeps prior explanations from earlier samples.

Additional witnesses check empty glyph ranges, adjacent bitmap banks,
cache replacement, short output slices, independent text allocation
failure and exhaustion of a reduced offset domain. Font tests check
candidate limits, exact buffer lengths, suffixes, masks and a zero
key. The sampling driver also tests slot 0x80000002, which can alias
a valid slot when a mutated guard allows doubling it.

The partial fonts row now gives storage of resolved face indices to
CtSession. Its lookup, replacement and invalidation run through the
generated native owner. The overlay still calls Apple APIs, handles
CF ownership and supplies native references. No source or test was
promoted on the strength of a sampled result.


### Update 7 verification

A clean export of 751da5b679 on macOS passed the peer and base
checks. All 142 tests passed on optimized native, sanitized native,
Pilot and Wasm. The Apple comparison matched 4,325,376 proof queries,
8,000,000 generated table observations, 2,097,152 CF replies and
1,000,000 UTF-8 inputs. The [evidence](evidence.json) also records
the 47 named replay cases and 107 refused bypasses. The same checks
without a Rust tree reported no live comparison and exited 2.

The full check exited 1. Stock and mixed each passed 57 Core Text
and 73 Apple cases. Both exceeded the unsafe-block limit (55 versus
53) and Swift line ceiling (23,066 versus 23,000). Both reported a
static variable in ModuleCarrier.swift. The six separately run
measurements and product checks passed. The generic dynamic driver
failed both window tests on each backend. Both boot builds lacked
on_interim. The two plan-specific window tests passed on each backend.
These results block rung 3.

## First audit, historical results

The independent review confirmed both complete source rows at rung 2.
It reported no wrong answer or trap on the unmodified implementation.
The four changed answers came from deliberate edits. The fixes add
observations of those answers and correct the check's reporting.

### F1. Four accepted edits

The [Rust recorder](oracle/tables.rs) produced 98 layout records and
269 cmap records. The added inputs cover both sides of each decision.

| Edit | Inputs and observations |
|---|---|
| M2, format 12 glyph zero | Two Unicode records for U+005F. A hit mapping to zero, including wrapped zero, must stop with no glyph. A miss reaches the second record and returns 24. Other hits exercise 1, 65535 and 65536. |
| M4, ValueRecord bit 15 | PairPos format 1 with bit 15 in either or both formats. Truncated pairs must fail. Complete records include zero and nonzero values. Controls include no bits and bit 14. |
| M5, class-zero rules | GPOS and GSUB format 2 context and chained context with null and non-null class-zero offsets. Even an empty set at a non-null offset prevents certification. |
| M9, format 4 ASCII mask | Segments starting or ending at 126 and 127. The glyph for DEL can be queried, but it cannot set the high bit of the second mask word. |

The ordinary K tests read the committed binary fixtures. The portable
check also compiles the four edits as isolated negative controls in
[mutations.py](oracle/mutations.py). The unmodified replay has to pass
and each altered replay has to return false. A compile error or trap
fails this gate.

[The separate audit replay](oracle/audit_faults.py) applied M1 through
M10 individually to a clean copy. The baseline passed. M1, M2, M8, M9
and M10 failed `test_ct_cmap`. M3 through M7 failed `test_ct_tables`.
All ten compiled. This check runs without any seeded controls.

### F2. A skipped comparison looked successful

The default non-Apple path and `check.sh portable` explicitly end with
exit 2, `status=incomplete` and `passed=false`. With a Rust tree they
compile the original private certification modules and compare raw
OpenType inputs. The portable declarations use uninhabited font and
table types. They cannot manufacture a Core Text object or answer.
Without the tree, the check reports no live Rust comparison, records
`rust_comparison=none` and leaves `rustc` null. Only the explicitly
requested `k-only` mode can succeed solely on committed replays.
It publishes no integration verdict.

### F3. The check changed tracked evidence

The check resolves caller-relative paths before changing directories.
It writes the run report and Apple case trace to `CT_SCRATCH`, which
defaults to `$CARGO_TARGET_DIR/coretext-k`. The checked-in
[evidence](evidence.json) and [case trace](oracle/cases.tsv) are
explicit snapshots of a reviewed Apple run. Scripts never publish to
these paths.

### Mutation samples beyond the reviewer edits

For each top-level implementation file I ran
`kmutate FILE.lsrk --root . --run 'bash oracle/sample.sh' --jobs 1`.
The runner joins the copied K with every ordinary replay and the
committed fixtures. New tests exercise signed CF endpoints, font loans,
fallback and training guards, clean-run tolerances, Thai and CJK cuts,
space and hyphen proofs, word-cache limits, tab retries, hanging and
glyphless placement. [Raw results](oracle/mutation/) preserve every
sampled site. [Equivalences](mutation-survivors.tsv) include earlier
samples whose sites changed when more K was added.

The samples count compiler errors and runtime refusals together. The
native runner also bounds execution with an alarm. Changing the binary
search in `ct_unit` to include the upper bound can leave it at the same
midpoint forever. The deterministic controls in the portable check
require an actual answer.

### Coverage and ownership

The 26 ledger paths match all 13,164 lines of the pinned Rust files.
Two sources remain complete at rung 2. The UTF-16 subset of ffi.rs is
partial at rung 2. Four more sources are partial at rung 1. The seven
replayed test rows are unchanged. Platform declarations, packaging
and ten test or support files remain at rung 0. No row claims rung 3.

K now converts signed CF token ranges into sorted, distinct UTF-8 byte
boundaries. The adapter passes locations and lengths, the UTF-16 map and
output storage. Cases include surrogate halves, duplicate and unordered
ranges, clipped endpoints, empty input and short loans. Rust retains CF
handles and session storage. The [source ledger](coverage.csv) and
[remaining boundaries](research.md#partial-file-boundaries) name the
other ownership gaps. The vendored base text module matches snapshot 006.

### Verification on compiler update 4

The portable path ran on macOS arm64. This lane did not run Linux.
From a fresh git archive I ran the portable comparison with a Rust tree,
then unset `RUST_TREE` and ran the default check in the same scratch
directory. Both wrote incomplete evidence and exited 2. The second run
did not inherit the first run's table counts. Explicit K-only replay
exited 0. Recursive diffs against the untouched export were empty.
The full Apple run used an immutable archive of fc787af1d. It also
left the source export unchanged and returned 1 for the failures below.

* Native O3, ASan/UBSan, Pilot and Node wasm each passed 85 ordinary
  tests and 21 compiled negative controls. Pilot exhausted no fuel.
* The live portable comparison matched the fixed layout and cmap
  records and one million generated inputs each for kern, GPOS, GSUB
  and cmap. Apple checks additionally compared 14 installed tables,
  11 faces, 3,604,480 proofs and 110 bounds operations.
* The sampler refused 312 of 320 changes. Both certify and fonts
  refused all 40, cmap refused 37, and each remaining file refused 39.
  All eight survivors have an equivalence explanation.
* For Q1, 95 separate adapter subprocesses each bypassed one K entry.
  All failed with the expected marker and no completed call to that
  entry. Every required entry was observed in an unmodified run.
* The Apple check stays red. Stock and mixed ran the same 57 passing
  Core Text cases and 73 passing Apple cases. Both failed the unsafe
  block count, Swift line ceiling and static state checks. The six
  normally ignored tests passed separately. Both plan-specific window
  tests passed on each backend. Both dynamic window tests failed on
  each backend and both boot builds lack `on_interim`.

The [machine-readable results](evidence.json) preserve failures,
diagnostics, coverage and completed call names. The [study](research.md)
describes the comparison limits and the ownership gaps that remain.
