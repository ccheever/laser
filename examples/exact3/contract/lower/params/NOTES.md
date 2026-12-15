# Joining the params group

Use sources.txt, or append `python3 -B oracle/join.py --body` after the
foundation and frozen records. Omit --body for a standalone module.
Use the original numeric sources only once per aggregate.

## For the lead

No change to the shared records requested. Tested with 378c10b8.
The group uses ClRange, CL_NONE and the foundation text and number
helpers. Six unchanged num files precede the group functions. The
module currently exports synchronous projections. Please keep the
full AST, package check and kernel fold calls open until those producers
publish the generations named in README.md. In particular do not treat
cl_params_rewrite or cl_var_tokens_rewrite as whole-file visitors.

For a batch, pack (full, token) pairs, then (identity, "") pairs even
for components with no params. Reserve five u32 words per bucket, with
1 + 8 * declarations + 2 * identities buckets in the adapter.
cl_params_resolver_new returns 0 on success. Keep those slots and the
original bytes together and immutable. Use cl_params_resolver_resolve
for one query, or cl_params_entries for a design in source order.
The latter returns four words per line. Codes 0, 1, 3 and 4 select
first value, unknown, ambiguous and repeated value. The following
three words are declaration index and diagnostic start and end.
Keep the line's ordinal to recover its span. Release both slices when
the borrowed generation ends. Capacity failure invalidates the batch.

## Aggregate inputs at 92c231f1b

The unchanged lead assemble() returned 66 paths, 19 in this directory.
Its release build stopped at LSR0101, LSR0102, LSR0107 and LSR0105.
The 13 locations are in locales/intersect, term/code, assets/bundled,
assets/sounds and sources/root_names. No location is in params.

For the lead, please load the omitted dependencies once. Adding these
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
