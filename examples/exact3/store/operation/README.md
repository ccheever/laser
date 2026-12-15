# Declared operations in Laser K

Experimental port of exact-operation at fa6a2bcc. Shipping Rust stays in place.
The interface below is the implementation plan. See coverage.csv for current evidence.
K uses the prefix op_ (OP_ for constants). Joined source keeps cached state private.

| Rust public surface, including root re-exports | K counterpart and owner |
| --- | --- |
| form::DIGEST, MAX_PARAMS, MAX_SLOTS, MAX_INSTRUCTIONS, MAX_STACK, MAX_READS, MAX_SETS, MAX_FIELDS, MAX_LITERAL_BYTES, MAX_KEY_ARITY | OP_DIGEST and OP_MAX_* from the operation table. K checks the schema and computes SHA-256 at build time. |
| form::Type (Text Int Bool), Compare (Eq Ne Lt Le Gt Ge), Instruction (Param Field Text Int Bool Bytes Compare And Or Not Key Require Set) | Table tags and op_instruction. K reads little-endian numbers and validates UTF-8. The backing bytes own literals. |
| form::Refusal.at/kind, Kind, Limit | op_decode returns indexed errors including operand types or limit, found, bound. No state published on rejection. |
| form::Builder.new/push/finish | op_begin, op_push, op_finish. K controls the write cursor, checks capacity before writing, patches count and validates before publication. |
| form::Fields.new/len/is_empty/iter and equality | Borrow native u32 words or encoded range. Use count, zero test and op_field in order. |
| form::Form.decode/bytes/params/codes/instructions, Checked.new/form | op_decode, op_checked. K allocates bounded local cache and owned copy. View is the original byte range plus validated offsets. |
| Value (Text Int Bool), Held (Yes NotHeld), Reads.Row/Error/key/field | Tag and payload words with UTF-8 ranges or scalar bits. Snapshot owner lends immutable key and field tables with opaque row and error IDs. K performs lookups. |
| Evaluation.new/default/verdict/reads/changes, Read.collection/key/found, Change.collection/key/row/fields/diffs | K resets and fills bounded evaluation storage. Ordered read and group entries identify the row and terms. Only final net fields publish. Diffs borrow the snapshot for prior values. |
| evaluate, Verdict (Changed Unchanged Refused NotHeld Arguments Stored Fault) | op_evaluate owns the stack, work counts, proposals and verdict. A key error clears everything observable for retry. |
| agent::EffectClass, Form.footprint, Footprint.effect/form_digest/params/codes/key_reads/set_count/total_set_fields/read_collections/write_collections | op_footprint owns sorted unique lists, static counts, effect and domain-separated digest. |
| CommitReceipt.0/as_bytes/to_hex/from_hex | 32 caller-owned bytes, op_to_hex and op_from_hex. K checks length and digits before publication. |
| dry_run, dry_run_with_nonce, DryRun.verdict/effect/changed_rows/changed_fields/receipt | op_decide preview mode. K owns the streaming transcript and optional nonce domain. |
| verify_receipt, verify_receipt_with_nonce, ReceiptCheck (Valid Drifted) | op_decide verify mode. K preserves actual counts and clears changes on drift. |
| EffectCeiling, DelegationPolicy.ceiling/allowed_collections/max_changed_rows/max_changed_fields, DelegationDenial (WriteNotPermitted ReceiptRequired ReceiptDrifted CollectionNotAllowed RowBudgetExceeded FieldBudgetExceeded) | Borrow policy words. K checks collections before access, ceiling before commit evaluation, receipt before budgets. |
| dry_run_authorized, dry_run_authorized_with_nonce, authorize_and_evaluate, authorize_and_evaluate_with_nonce | op_decide authorized preview and commit modes. Static denial resets evaluation. Dynamic denial clears changes. |
| Candidate.id/form/arguments, ProbeEntry.id/affordance, Affordance (Ready Denied Refused NotHeld InvalidArguments StoredMismatch Fault), probe_affordances, probe_affordances_with_nonce | op_probe consumes a bounded prefix in input order and publishes each completed entry into the caller's slice. |

The caller owns the immutable snapshot, arguments, catalog, output storage and actual commit.
No job survives a call. Discard unpublished output on a trap. Charge on that path is unknown.
Rust in oracle/ is test and comparison scaffolding only.
