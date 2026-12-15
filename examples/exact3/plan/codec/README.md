# Format-7 codec

The build owner reads the same format.json as schema. Its validated tape
lives only for generation. The codec keeps each table's UTF-8 name,
digest and field descriptors as immutable K data. The generator writes
only to unpublished scratch. A zero result discards the whole attempt.
A caller can retry with a larger buffer. Schema supplies the typed
accessors, fixed prefix, table IDs and mask constants.

| Rust build/codec.rs product | K interface | Owner |
|---|---|---|
| write_table_ids | plan_write_table_ids, PLAN_TABLE_COUNT, plan_table_name, plan_codec_table_digest, plan_schema_*_mask | Build owner publishes the descriptor bytes. One read-only image serves all decoders. |
| populated_tables_mask, uses_components_format, uses_frames_format, optional_table_digests | plan_populated_tables_mask, plan_uses_components_format, plan_uses_frames_format, plan_optional_table_digests | Plan owner lends tables. Optional digest traversal keeps ascending ID order. |
| write_decode_and_validate | plan_codec_header, plan_codec_directory, plan_decode_admitted, plan_validate_admitted | Caller lends the immutable input. The decode job owns a candidate header, pools, tables and cells. It discards the candidate on the first failure. |
| write_encode_and_structure | plan_encode, plan_structure | The output owner appends a private suffix and publishes the new length only on success. Temporary ID maps and code marks belong to the job. |

The name of the runtime digest lookup distinguishes it from the schema
compiler's plan_table_digest. The root ledger records the implemented
subset. Builder, semantics and collection should use the root join.

## Joining the reader

Call plan_decode_admitted with the immutable data, a PlanMask, GUI
(0), terminal (1) or snapshot (2) mode, snapshot name, static row
flag and fresh staging. Pass a PlanCodecView from plan_codec_view,
Arena[PlanText], Arena[PlanTable], Arena[u64] and u32 scratch. On
ordinary failure the arenas are empty again and the view is unchanged.
The projection needs one word per page and slot, five per derive and
resource, and two per argument. Capacity refusal carries required and
available counts. Keep the input alive through the last read. A
non-static row decode materializes all rows. Static decoding lends
nodes and bindings, including empty tables. Both forms currently
borrow text and byte pools. plan_codec_scan stops at the body start.
Use plan_validate_admitted for a separately assembled plan. Only pass
descriptors constructed by the row owner. Validation assumes one
contiguous text loan, with header strings in that loan as well.

The root check includes codec/check.sh. It compares all 1,949 captured
decoder calls from format, list_maxima and query including 40 exact
re-encodings. It runs 1,948 on the three test arms. The damaged
20,000-component graph runs natively. Another 111 decoder calls
exercise boundary values, giving 2,060 total. Validation has 40
captured cases and four additional header priority cases. Sixteen
captured structure images and ten generated images expose string
ranks through bytecode. None of these counts is a whole test suite.

## Persistent plans

For the public decode operations use plan_decode or plan_decode_static
with the same mask, mode and entry. Both require a fresh live PlanStrings
from plan_strings_new. The static owner keeps the original bytes live.
The ordinary owner supplies four more fresh byte arenas for header
labels, string contents, value bytes and instructions. The decoder
validates before copying these pools. The source can be dropped on
success. The caller releases all seven arenas with the plan. On failure
the session key remains valid for retry with empty stores.

To use plan_encode, plan_structure or plan_validate_admitted on an
owned plan, pass an empty row loan and copy the two binary pools into
temporary slices with plan_codec_loan. Use plan_codec_owned_text
to obtain a flat text slice and corresponding header. Rebuild that
scratch after each edit. Header labels have separate storage because
editing a pooled string can relocate every string in the pool.

The fixed buffer sizes in oracle/probe.lsrk apply only to the fixture
checks. Production uses caller-sized slices and growing arenas.

## Generated comparisons

The native check streams a seeded corpus through all seven Rust
decoders. A single immutable allocation backs the static calls. Each
decode variant sees one million inputs. Compare success bytes and
the named Rust errors, including the nested code location, diagnostics
and requested host. The generator varies the fixed prefix, UTF-8,
header mask, extension digest, sparse directory, pools and typed body.
Use a real builder source for snapshots requiring refresh. A snapshot
entry without that source or an activity exercises WrongEntry.

## Typed callers

The wire has one representation for a missing optional row reference.
A manually assembled Rust plan can still contain Some(u32::MAX).
The options variants of plan_validate_admitted, plan_encode and
plan_structure take a byte per optional ID in header order followed
by table, row and field order. This disambiguates the sentinel for
validation and header emission. A decoded plan passes an empty slice.
Five oracle cases combine that row value with overlapping invalid
header references and check the first error and both output images.

## Cargo integration

The adapter replaces build/codec.rs in a disposable Cargo tree.
K supplies the declarations' values through plan_adapter_catalog and
plan_table_name. Rust formats the constants and interns K label bytes.
The two constant functions in the Rust reference become ordinary
runtime functions in this test build. Both call K on every lookup.
The scratch build targets the standard library. The shipping crate
and the generated const API in that crate remain unchanged.

Rust projects typed rows into flat fields in schema order and lends
the header, text, data and code columns. K computes populated masks,
optional digests, complete encoding, design marks and structure bytes.
K also admits tables, validates rows, selects the first diagnostic,
indexes the string pool and chooses which rows can borrow static
storage. It measures scratch and output capacity before the caller
retries. Rust reconstructs only the accepted carrier types or a
matching PlanError. Its generated field mapper uses the public
IconPathId accessor. Static nodes and bindings borrow the input.
Ordinary decoding uses plan_decode. The output holds copies of the
K-owned labels, text, data and code after candidate publication. Static
decoding uses plan_decode_static and returns loan offsets. The Cargo
gate compares the names and ignore status of all exact-plan tests
between the unmodified build and the scratch substitution.

Run `codec/check.sh integration` for the Cargo substitution and the
early-return checks alone. The main command reruns both after the
differential checks. An independent binding substitutes an early
return for each of the seven calls. The comparison must fail in all
seven runs, with the corresponding omission marker and a panic.

For extra mutation testing export PLAN_CODEC_VECTORS as the work
directory printed by a successful codec check. From the plan root
run the following for each implementation file, changing f as needed.

```bash
f=codec/header.lsrk
kmutate "$f" --root . --run "python3 -B codec/oracle/fault.py $f" --timeout 150
```

The oracle has 1,739 lines of source and an 11-line launcher. The
adapter has 572 Rust, 170 Python and 221 K lines. Generated bindings
and field projections are scratch outputs. No adapter counts as a port.
