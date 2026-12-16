# Effects findings

[observed] The first width run disagreed on case 64. A dashed
side with -0 width, no cells and no scale became +0 in the
Rust build and stayed -0 in K. The clamp now keeps only strictly
positive widths. The rerun included negative zeros and NaNs.
The rounding expression goes through base_floorf. Luminance
uses base_m_f_powf. Both come from the shared libm selection.

[observed] Box shadows count top-level commas before parsing the
first token. Glyph shadows reject a top-level comma even if an
earlier token is invalid. K first counts separators without
allocating a list of strings. The color request can interrupt a
row. K retains its length count and whether the run of lengths
has ended. A palette of four valid colors still makes the fourth
request before refusing. The stock trace also records requests
on failed parses. The caller owns staged typed values.

[observed] Space and stroke deliberately use different whitespace
rules. Velocity splits on Unicode whitespace, including vertical
tab. Translate splits on exactly five CSS separators. The schema
rotation provider consumes the same set. Axis-only triples reject
a trailing point in each component. Losing that check in just
the middle component escaped the first fixed replay.

[observed] During harness development, an inserted platform
counter followed a Rust tail expression without a semicolon and
the replay omitted parentheses on a shift comparison (LSR0010).
Both were corrected in the harness. The scalar bridge and web
branch remain separate from the production K source.

[observed] The expanded generated comparison also checked both
renderers for successful shadows and palettes, and the optional
parse wrappers against check. Every 64th iteration it renders
a synthetic axis and a structured backdrop list of up to twelve
operations. These values can include nonfinite arguments and
repeated operations. The one million iterations completed with
no mismatch. The extra rendering checks use the same inputs and
are excluded from the entry count.

[observed] All 61 selected changes failed the focused replay.
The first 40 random changes to the transform unit exposed four
survivors. The empty first word has a second refusal in sc_axis.
One new set of vectors and two direct ABI checks rejected the
other three on rerun. All 40 changes in the color request unit
were rejected on the first pass.

[observed] Of 160 random changes across the four source units,
148 failed immediately and none timed out. Three more were
distinguished by additional checks. See mutation-survivors.tsv
for the other nine. Enumerating 16,777,216 RGB triples with
the pinned libm and binary32 weights found no color exactly at
0.83077. Only (32, 32, 32) reached 0.014443844 exactly. The
generator now repeats that enumeration as a reachability check.
It does not count these triples as generated grammar inputs.

[observed] The effects group check on 9d7587d8 compared
23,796 fixed records and 85,000,000 generated inputs across entries.
All 996 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 61 seeded changes
and distinguished all 184 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 4,687 approved and 2,027 residual
sites. Wasm had 4,687 approved and 2,027 residual sites.

[observed] All twelve effects bindings were individually reached
and distinguished. Of 2,871,209 generated powf calls, 269,969
differed between the platform and libm by one ULP. All 796,064
floorf calls agreed. The K differential used libm throughout.

[observed] The source-only build at 33d225c5b matched the joined
source, archive and Wasm byte for byte. Repository checks passed
all 22 cases, issue validation and 1,840 references in 299 LLPs.
The regression trace was added to the root after this standalone
run. It was also run separately on the integrated test binary.

## Ownership pass

[observed] The starting port reproduced 3,456 fixed records and ran
146 focused tests on three arms. The shared ledger failed before
compilation, so this pass uses the lead's production join, oracle
workspace and binding instrumentation directly. The group runner
adapts environment/oracle/standalone.py. The first matched workload
parses seven backdrop strings, renders CSS or a named refusal and
drops each result. The driver rotates Rust, integrated and Rust
control order for nine samples after 7,000 warmups per process. The
first median paired change was +76.9% over 140,000 calls. Peak RSS
includes process startup and the Rust carrier. These noisy samples
do not establish parity. The final baseline is rerun after changes.

[observed] On compiler 3214567e public functions reject a callback
parameter with LSR0105. Effects retains a caller-supplied generic
picker. K now owns which grammar calls require a link and when each
link is published. A Mutex protects the bytes across host calls.
Repeated publication, independent slots, native and web admission,
invalid slot and short state run in the focused K replay.

[observed] The staged layer parser matches 3,456 stock records, including
the order of color requests on failures. K stores accepted shadows in
ten-word rows, shares identical colors through the common table and
uses tag 8 for an absent color. On a fourth palette entry K continues
resolving all words while retaining only the first three colors. The
short-output test retries two transparent layers with one color slot.
The first grouped edit parameter only made the first slice writable.
Spelling edit on each slice eliminated LSR0105. The 149 tests passed
on the three native and interpreter arms after that correction.

[observed] Stock Rust rejected the first HDR assertion in
check_sides. Linear Rec. 2100 white converted to linear sRGB at
[4.000000000000005, 3.9999999999999964, 4.0]. The comparison now
checks every output bit against the converted source half. This
retains the out-of-gamut test, including the negative green channel
on the Display P3 half. The 151 focused tests and both copies of
the vector example passed with the side adapter.

[observed] The initial sampled layer sweep accepted a change that
joined the kind checks with AND. The underlying tokenizer rejects
invalid kinds on a fresh parse too, but a malformed resume can
return a different error. Another change let the count reach nine
when a caller corrupted the resumed state and supplied extra space.
The new misuse case checks both. The normal grammar rejects the
ninth comma-separated shadow before any row is stored.
