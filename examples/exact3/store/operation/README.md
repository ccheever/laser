# Declared operations in Laser K

Experimental port of exact-operation at fa6a2bcc. Shipping Rust stays in place.
[Coverage](coverage.csv) maps the 14 inputs to their [evidence](evidence.json).
See [research](research.md) for limits, missed cases and the timing sample.
K uses the prefix op_ (OP_ for constants). Joined source keeps cached state private.

| Rust public surface, including root re-exports | K counterpart and owner |
| --- | --- |
| form::DIGEST, MAX_PARAMS, MAX_SLOTS, MAX_INSTRUCTIONS, MAX_STACK, MAX_READS, MAX_SETS, MAX_FIELDS, MAX_LITERAL_BYTES, MAX_KEY_ARITY | OP_DIGEST and OP_MAX_* from the operation table. K checks the schema and computes SHA-256 at build time. |
| form::Type (Text Int Bool), Compare (Eq Ne Lt Le Gt Ge), Instruction (Param Field Text Int Bool Bytes Compare And Or Not Key Require Set) | Table tags and op_instruction. K reads little-endian numbers and validates UTF-8. The backing bytes own literals. |
| form::Refusal.at/kind, Kind, Limit | op_decode returns indexed errors including operand types or limit, found, bound. No state published on rejection. |
| form::Builder.new/push/finish | op_begin, op_push (op_append for FFI), op_finish. K controls the write cursor, checks capacity before writing, patches count and validates before publication. |
| form::Fields.new/len/is_empty/iter and equality | Borrow native u32 words or encoded range. Use count, zero test and op_field in order. |
| form::Form.decode/bytes/params/codes/instructions, Checked.new/form | op_decode, op_checked. K fills caller storage for a bounded cache and checked copy. View is the original byte range plus validated offsets. |
| Value (Text Int Bool), Held (Yes NotHeld), Reads.Row/Error/key/field | Tag and payload words with UTF-8 ranges or scalar bits. Snapshot owner lends immutable key and field tables with opaque row and error IDs. K performs lookups. |
| Evaluation.new/default/verdict/reads/changes, Read.collection/key/found, Change.collection/key/row/fields/diffs | K resets and fills bounded evaluation storage. Ordered read and group entries identify the row and terms. Only final net fields publish. op_diff borrows the snapshot for prior values. |
| evaluate, Verdict (Changed Unchanged Refused NotHeld Arguments Stored Fault) | op_evaluate owns the stack, work counts, proposals and verdict. A key error clears everything observable for retry. |
| agent::EffectClass, Form.footprint, Footprint.effect/form_digest/params/codes/key_reads/set_count/total_set_fields/read_collections/write_collections | op_footprint owns sorted unique lists, static counts, effect and domain-separated digest. |
| CommitReceipt.0/as_bytes/to_hex/from_hex | 32 caller-owned bytes, op_to_hex and op_from_hex. K checks length and digits before publication. |
| dry_run, dry_run_with_nonce, DryRun.verdict/effect/changed_rows/changed_fields/receipt | op_decide preview mode. K owns the streaming transcript and optional nonce domain. |
| verify_receipt, verify_receipt_with_nonce, ReceiptCheck (Valid Drifted) | op_decide verify mode. K preserves actual counts and clears changes on drift. |
| EffectCeiling, DelegationPolicy.ceiling/allowed_collections/max_changed_rows/max_changed_fields, DelegationDenial (WriteNotPermitted ReceiptRequired ReceiptDrifted CollectionNotAllowed RowBudgetExceeded FieldBudgetExceeded) | Borrow policy words. K checks collections before access, ceiling before commit evaluation, receipt before budgets. |
| dry_run_authorized, dry_run_authorized_with_nonce, authorize_and_evaluate, authorize_and_evaluate_with_nonce | op_decide authorized preview and commit modes. Static denial resets evaluation. Dynamic denial clears changes. |
| Candidate.id/form/arguments, ProbeEntry.id/affordance, Affordance (Ready Denied Refused NotHeld InvalidArguments StoredMismatch Fault), probe_affordances, probe_affordances_with_nonce | op_probe consumes a bounded prefix in input order and publishes each completed entry into the caller's slice. |

## Reproduce

Use the lane environment, pinned Rust workspace and local toolchains. Run
from this directory. The second command below runs the entire gate and
rewrites evidence.json on success. The third runs the optional rename
workload once, printing alternating pairs of raw nanosecond samples.

```bash
source /Users/ccheever/k-port/lanes/store-operation/lane-env.sh
./check.sh
./check.sh bench
```

The gate builds the reference with Cargo offline and locked. It generates
both the K constants and the adapter enums from tables/operation.json,
then builds a joined K module using join.sh. All generated files, Cargo
targets and vectors live in lane scratch. Keep several GiB free. The
three test workers partition 980,494 calls across 115 modules to fit
Pilot fuel. The full stream compares decode results, ordered reads and
changes, key errors, denials, counts and receipts. Rebuild also checks
every decoded packet in the native differential.

The smaller focused suite exercises checked copies, builder retries,
private state, callback order, footprints, probe capacity and SHA. It
runs on native O3, ASan/UBSan, Pilot and wasm32. Only this suite runs
on wasm32. The generator has separate positive and negative cases.
Mutations run against frozen answers. A compile error alone cannot
kill a runtime mutant. The allocation mutation specifically requires
the compiler to reject the inserted allocation.

## Ownership and ABI

The caller owns input, snapshot, checked storage, output buffers and
the actual commit. K owns the stack, validation, cursor, temporary
hashes, proposals and decision to publish. Mutable slices are disjoint.
Borrow results only until the underlying bytes or evaluation change.
There is no asynchronous task or cancellation operation. A failed key
read clears observable evaluation state. Retry with fresh answers.
Discard unpublished work on a trap. Its charge is unknown.

- op_schema reads the pinned ordered JSON grammar, up to 8 KiB. It
  checks scalar and header layouts and active and retired tags, emits
  widths, digest, limits, tags and declarations. table.c only reads and
  writes files. Header handling and operand codecs specialize the
  table at this pin. Changing layouts requires changing K.
- Form bytes start at zero. Cache word zero gives the count, followed
  by up to 96 u32 offsets. A cache may only accompany its checked bytes.
  op_describe also fills the typed view used by the adapter. op_call is
  private to that trusted adapter. Use op_execute for untrusted packets.
- A value uses two u64 words. Tag 1 holds a UTF-8 offset in the low
  32 bits and length in the high 32. Tag 2 holds signed integer bits
  and tag 3 a Boolean. The form and borrowed strings share a byte pool.
  Each snapshot row holds collection, arity, presence, handle, field
  count, key values and field-number/value triples. Presence 0 through
  3 means not held, absent, found or key error.
- Refusal bits 0–7 give the Kind in declaration order from 1, 8–15
  the instruction index plus one (zero for header), 16–19 the limit,
  20–31 the bound or expected type and 32–63 the observed value.
  Status 19 means insufficient storage, 20 malformed input and 21
  a snapshot error. Requests 22 and 23 suspend for a key or field.
- Policy words hold mode (evaluate, preview, authorized preview, verify,
  commit), nonce-present flag, nonce, ceiling, row and field limits,
  collection restriction flag and optional allowlist. Receipts use a
  separate 32-byte buffer.
- Evaluation uses 452 u64 words. Words 0–2 hold verdict and details,
  3–5 the read, group and proposal counts, 6–8 work counts, 9 the key
  error, 10–14 denial, detail, actual counts and effect, 15–17 pending
  request, slot and field. Reads begin at 32 with stride 12. Group slots
  begin at 128, proposals at 136 with stride four, row offsets at 392.
  Only entries within published counts are live.
- op_probe consumes seven words per candidate and returns nine words
  and 32 receipt bytes per entry. Its two progress words publish the
  completed prefix and remaining output capacity even on a later key error.

## Host boundary and accounting

The adapter constructs a disposable Cargo overlay. Tests and the dependent
come from the reference. The overlay retains Rust types, borrowed views,
iterator formatting, the builder Vec and conversions between Rust enums
and ABI words. It zips borrowed candidates to output slots, asks K to
decide each one and maps the result back to Affordance. K's packed catalog
loop is checked directly by the oracle. Rust satisfies each requested
Reads callback once. K replays the saved prefix on resumption. The shim
can grow its staging buffers for oversized pools. It relies on generated
unsafe bindings behind safe slice wrappers. Only that generated module
gets the unsafe-code lint exception.

Scaffolding counts by physical lines excluding generated output are
1,450 in oracle/ excluding its subdirectory, 798 in oracle/adapter/,
293 in tests/, 19 in table.c and 43 in the two shell entry points.
The top-level K sources total 1,442 lines including the 76-line K
bridge. None of the harness or adapter lines count as ported Rust.
