# Joining the params group

Use sources.txt, or append `python3 -B oracle/join.py --body` after the
foundation and frozen records. Omit --body for a standalone module.
Use the original numeric sources only once per aggregate.

## For the lead

R6 is resolved. The lead ledger now contains just the four foundation
rows. The five assigned files each have one group row.

The frozen records and ABI signatures are unchanged. For resolver data,
use the explicit identity marker below. An empty token is a legitimate
public input and no longer denotes a standalone component.

The group now supplies base.txt listing the six shared numeric modules.
The earlier join omitted writer, digits and text, producing LSR0102 for
num_byte, num_bytes, num_char, num_float, num_format, num_scalar_valid and
num_unsigned. The unchanged lead assembler resolves the paths and
deduplicates records, decimal and lib. All six agree byte for byte with
vendor.txt. The Update 4 join included 201 files with all 16 params
implementations. It passed verification and release library build
with 10,865 of 18,326 sites certified and 7,461 residual checks.

The aggregate still needs a checked view generation with pre-expansion
source spans, the merged design fold and a per-column kernel evaluator.
See BLOCKERS.md for reproducers. Do not treat word or template edits as
a whole-file visitor. All workspaces in these bindings are borrowed.
Discard their contents when releasing the matching source generation.

For a batch, pack (full, token) pairs followed by standalone component
identities. Each identity is its byte length and CL_NONE as two little
endian u32 words followed by its UTF-8 bytes. A zero second length
always denotes a parameter with an empty token. No bounded pair can
carry CL_NONE bytes. Reserve five u32 words per bucket, with
1 + 8 * declarations + 2 * identities buckets in the adapter.
cl_params_resolver_new returns 0 on success. Keep those slots and the
original bytes together and immutable. Use cl_params_resolver_resolve
for one query, or cl_params_entries for a design in source order.
The latter returns four words per line. Codes 0, 1, 3 and 4 select
first value, unknown, ambiguous and repeated value. The following
three words are declaration index and diagnostic start and end.
Keep the line's ordinal to recover its span. Release both slices when
the borrowed generation ends. Capacity failure invalidates the batch.

For the indexed entry path allow two additional scratch words per
declaration after the four-word output records. For collision detection
lend four words per input. For reachability lend four words in marks
and one in unused per declaration. Only consume output prefixes. The
existing compact buffer calls remain supported using scans.

## Aggregate inputs at 92c231f1b

The unchanged lead assemble() returned 66 paths, 19 in this directory.
Its release build stopped at LSR0101, LSR0102, LSR0107 and LSR0105.
The 13 locations are in locales/intersect, term/code, assets/bundled,
assets/sounds and sources/root_names. No location is in params.

This is historical. The next lead merge added these dependencies. Adding these
ten paths ahead of types.lsrk in scratch made the same aggregate verify
with 2,933 of 5,196 sites certified. This list follows those four
groups' standalone joins. It adds no shared record fields.

```
vendor/base/number.lsrk
vendor/plan/types.lsrk
vendor/plan/reader.lsrk
vendor/plan/code/layout.lsrk
vendor/plan/code/decode.lsrk
assets/vendor/plan/paths.lsrk
assets/vendor/base/004/digest.lsrk
sources/vendor/base/table.lsrk
sources/vendor/types/shared.lsrk
sources/vendor/types/url.lsrk
```

## Earlier integration at 3ef372b28

The lead now supplies base 005. The standalone join prepends vendor.txt.
The aggregate gets all six num modules before params. Its first three
come from vendor/num and the assets manifest also lists the other three.
The group no longer emits a second copy in sources.txt or --body.

For the lead, please deduplicate resolved Plan paths before the assertion
in oracle/groups.py. term/base.txt contributes ../plan/types,
../plan/reader, ../plan/code/layout and ../plan/code/decode under base.
These resolve to the four paths that vendor_deps also adds. The assets
manifest independently repeats plan/types, plan/paths and num/{records,
decimal,lib}. Use vendor/plan/semantics/paths for the second Plan file.
The two path sources differ only by a final blank line.

The unmodified assemble() raised AssertionError on the path count.
The scratch join kept the first instance of each source after stripping
imports, expanding tabs and ignoring the final blank line. The resulting
118 of 127 inputs verified and built as a release library, 5,932 of
10,170 sites certified. No production file was edited outside params.
