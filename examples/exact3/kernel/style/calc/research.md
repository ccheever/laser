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
