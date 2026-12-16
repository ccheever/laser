# Calculation trees

[observed] The first native build stopped with “invalid assignment
target” at v *= x. Using v = v * x worked. The next verify reported
a failed Lean cutpoint in the unchanged ks_profile_parse at function
611 and again at 587 after changing join order. Separating its
narrowing loop did not fix that failure. The same JSON contained
LSR0105 on the new clamp shift, where 3 - left was inferred
against the u64 operand. Widening the shift explicitly fixed the
joined verification with the original colors file and order. The
first proposed narrowing helper also failed on an unbound call.
The workspace guard needed parentheses around a right shift before
a comparison (LSR0010).

[observed] The generated comparison stopped at grammar.rs line 58
with BoundsTrap. Calling eq_at on every dash in a short owner
expression can read beyond the end. The shared bounded prefix
test now checks both names. Rerunning seed 497053 passed a million
inputs for each of the number, container unit, owner candidate and
raw node readers. The four accepted counts were 659,032, 444,886,
375,218 and 625,854. For a failed read the cursor offset matters.
For every accepted node we checked the author limits and compared
its bytes after re-encoding.

[observed] The first 1,087 stock and integrated records matched.
The focused replay passed 46 tests across O3, forced ASan and
UBSan, Pilot and Node Wasm, then 50 with exact workspace, raw
size, handle and sort checks. The original parser and wire files
remain at their hashed paths. The private observer copies the
corresponding function bodies within the temporary comparison
crate. Production builds have no observer.

[observed] The first controls for fold and codec refused an extra
parenthesis probe (51 passed and one failed). I counted a product
inside min as another function level. Only the sum inside that
product adds a level. The corrected probe uses 32 and 31 functions
plus that sum. The malformed-tree, reciprocal and parenthesis
probes brought the focused suite to 53 passing tests per arm.

[observed] Of 160 kmutate changes 151 failed immediately. Six
more failed on reapplication with explicit malformed headers,
a truncated segment and duplicate terms that must stay separate.
Three syntax edits remained equivalent. The guard and downstream
decimal checks are detailed in mutation-survivors.tsv. The final
unchanged native control passed all 55 tests.

[observed] The separate arithmetic run at seed 58121077 compared
1,000,000 random trees including nonfinite operands and optional
percentage bases. Both implementations returned a number on 944,056
and no number on the rest. A million narrowings and CSS rem literals
also matched. The clean build without Rust produced a 912,920-byte
archive and a 949,241-byte Wasm. The focused 55-test replay also
passed on Node.

[observed] The calc group check on 2f0700f0 compared
17,303 fixed records and 51,000,000 generated inputs across entries.
All 708 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 47 seeded changes
and distinguished all 143 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 3,960 approved and 1,639 residual
sites. Wasm had 3,960 approved and 1,639 residual sites.

[observed] The clean production source, static library and Wasm
all matched the checked build byte for byte. Repository checks
passed 22 tests, issue format and 1,701 references in 271 documents.

[observed] The resumed group check uses a focused join with the lead's
vendor snapshot and a disposable style and SVG workspace. The initial
stock invocation lacked the locked libm development dependency. Restoring
that declaration produced 1,087 matching inherited vectors. The canonical
printer adds 150 raw tree vectors, with 61 passing tests on the three
native and interpreter arms. The frames store a slot counter separately
from clamp presence, allowing absent and empty children in raw inputs.
The number writer borrows the unchanged num provider.

[observed] baseline.json records nine alternating release comparisons
on 140,000 calls after 7,000 warmups. Each call parses, prints and drops
a comparison or refuses the input. All seven outputs and the checksum
agree. The first run includes the K printer, literal, arithmetic and wire
paths and the original Rust parser. wait4 measures process peak RSS and
can include memory inherited from the launcher. Timing includes adapter
allocations. The shared machine and noisy control preclude a parity claim.

[observed] The simplifier consumes a preorder forest backwards and links
its scratch rows by index. Each reduction detaches the children before
merging them. Negation of a sum can allocate additional wrappers, so the
adapter retries from the original pairs on a short workspace. Extending
the printer cases to products, double inversion, negation, distribution
and the folded wire bytes gave 1,409 matching records and 68 tests on
all three arms. The shared consumer snapshot remains separate from this
transient scratch.

[observed] The first parser overlay passed 153 style and 30 SVG tests
in both builds. The bypass audit then failed with
`AssertionError: ['ks_calc_local_text', 'ks_calc_localize']`. The probes
did not exercise local text or convert a local leaf to a point. Added
observations of all four edges and owner text. The next check must
also distinguish the staging and substitution calls.

[observed] A local K scanner replaces cssparser on the length path.
It keeps original byte offsets and decodes escapes at lookup. The
parser reserves sum and product headers and the simplifier consumes
singleton groups. A segment link is an input. Fixed CSS limits and
wire limits are separate. The 97 initial parser records compare the
first error, candidate selection, canonical bytes, flags and compact
forms. K reads the shared record and the original num and environment
implementations through the group join.

[observed] The replacement index keeps six u64 words per slot and six
for metadata. Under the Rust mutex, K rethreads both chains on growth,
checks a slot's nonreused ID, and preflights both predecessors before
unlinking either chain. The adapter supplies the generic key, hash,
weak upgrade, actual Arc, and a resizable slab. Slot zero is reserved.
The two stock intern tests stress 4,096 live keys and eight concurrent
writers. The first fallback and dual-index overlay replayed 1,604
records, passed both suites (153 and 30) and rejected the two previously
missed binding skips. Its four seeded million-input jobs agreed.

[observed] The wire admission path checks the original preorder pairs
against the K parse of K canonical CSS. No Rust parser is involved in
that round trip. Text entries request the outside row's conversion,
then compare its entire key, including StyleId, in K. The reader remains
a Rust carrier, including the final advance by K's count. The wire cases
check the reader position after early errors. The shared comparison
pool stages one resolved tree for a wide comparison. Repeated queries
still create new projections in the Rust ABI. A caller that retains a
snapshot must retire it when its environment changes.
