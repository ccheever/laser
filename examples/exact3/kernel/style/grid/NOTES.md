## For the lead

No new shared declarations. Pass raw UTF-8 to ks_grid_placement
with eight words and a scratch byte slice of three times input
length plus three. Each four-word edge holds a GridLine tag,
a magnitude with the sign in bit 31, and name offset and length.
Only publish a pair when the result is true. ks_grid_css takes
two typed edges and their decoded names. It returns the required
length, as do ks_grid_identifier and ks_grid_scalar. ks_grid_words
uses the same scratch size for flow, alignment or none in modes
zero through two. A successful enum result is the wire tag plus
one. Zero reports a refusal.

For track lists the lexical bridge asks ks_grid_token about a
decoded identifier, function or unit in modes zero through two.
Tags 12 and 15 request the original source range for the calc
owner. In the low byte of each token put this tag or 16 for a
number, 17 for an integer, 18 for a percentage, 19 for a name
block, 20 for the end of a block or 21 for a comma. Keep the
nonnegative repeat count capped at 65,536 in bits 8 through 31
of an integer. The high word holds the binary32 numeric value
or normalized percentage. Zero denotes an unsupported token.

Give ks_grid_template one output word per input token. Zero
means failure, all ones asks for sufficient workspace. In a
successful prefix the low words are px, percent, fr, auto,
min-content, max-content, calculation, fit px, fit percent,
minmax, repeat, end repeat and line name in order from one.
Minmax is followed by two breadths. The high words hold number
bits, source token index for names and calculations, or repeat
count. Counts 65,536 and 65,537 mean auto-fill and auto-fit.
Check ks_grid_allowed before materializing a parsed list.
Resolve calculation requests in the original canonical mode.
Reject the entire list on an undefined request.

The parent build stops at oracle/shared.py:70 with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
Reconcile the SEAMS.tsv waiting list with the current ledgers, including
the 1221 and 219 line counts from the lane brief. The group uses the
same workspace, toolchain, generator setup and calc overlay independently.
Use ./check.sh joined build to reproduce the parent build.

The new scanner accepts one source window and produces token, span,
data and event scratch. For inputs or retained text beyond u32::MAX,
please provide a shared continuation API for calc input and segmented
UTF-8, including a final-window indication and u64 offsets. The existing
KsGridTracks fields work as local handles. A Rust client borrowing
nested Vec and Comparison values still needs a stable projection.
