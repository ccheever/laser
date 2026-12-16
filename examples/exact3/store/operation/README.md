# Declared operations in Laser K

Experimental port of exact-operation at fa6a2bcc. Shipping Rust stays in place.
[Coverage](coverage.csv) maps the 14 inputs to their [evidence](evidence.json).
Vendor [shared/operation.lsrk](shared/operation.lsrk) as described in
[EXPORTS.md](EXPORTS.md). See [research](research.md) for limits, missed cases and the timing sample.
K uses the prefix op_ (OP_ for constants). Joined source keeps cached state private.

| Rust public surface, including root re-exports | K counterpart and owner |
| --- | --- |
| form::DIGEST, MAX_PARAMS, MAX_SLOTS, MAX_INSTRUCTIONS, MAX_STACK, MAX_READS, MAX_SETS, MAX_FIELDS, MAX_LITERAL_BYTES, MAX_KEY_ARITY | OP_DIGEST and OP_MAX_* from the operation table. The standalone K build uses committed constants. The gate checks regenerated K and SHA-256 against the pinned table. |
| form::Type (Text Int Bool), Compare (Eq Ne Lt Le Gt Ge), Instruction (Param Field Text Int Bool Bytes Compare And Or Not Key Require Set) | Table tags and op_instruction. K reads little-endian numbers and validates UTF-8. The backing bytes own literals. |
| form::Refusal.at/kind, Kind, Limit | op_decode returns indexed errors including operand types or limit, found, bound. No state published on rejection. |
| form::Builder.new/push/finish | op_begin, op_push (op_append for FFI), op_finish. K controls the write cursor, checks capacity before writing, updates count and validates before publication. |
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

Set LASER and LASER_LEAN_CHECK to the compiler and checker, with
writable LASER_CACHE_DIR and CARGO_TARGET_DIR. Use absolute environment
values so they keep their meaning across directory changes. The full
gate also takes RUST_TREE pointing at the pinned Exact3 workspace.
Set EXACT3_PIN to the reference revision. The gate reads the K commit
and source hash from laser --version, checks both executables' hashes
and records the version of rustc selected in that workspace. Supply Clang, ar, Bash, Python 3, Node,
rustup, the pinned toolchain and offline Cargo registry via the environment.
On macOS the runner selects native Clang with xcrun and honors SDKROOT.

Run any of these from the crate directory. The first needs no Rust
checkout. It regenerates the published module, checks every public
signature and compares the K source byte for byte. The second writes evidence.json on success. The third prints
the optional paired rename samples.

```bash
./join.sh
./check.sh
./check.sh bench
```

The gate builds the reference with Cargo offline and locked. It generates
K constants, adapter enums and the full Rust build artifact from
tables/operation.json. It compares the constants with constants.lsrk and
all 4,040 source bytes with Cargo's operation.rs. The Rust readers and
writers are comparison output only. The adapter calls K at runtime. The check compares the focused
Rust answers and generated schema tests byte for byte with the committed
K vectors. Intermediate files and the full binary streams live under
CARGO_TARGET_DIR/operation-check. Keep several GiB free. The
three test workers partition 980,516 calls across 23 modules to fit
Pilot fuel. The full stream compares decode results, ordered reads and
changes, key errors, denials, counts and receipts. Rebuild also checks
every decoded packet in the native differential. A separate seeded
native pass compares a million generated packets against Rust on
op_finish, op_checked and op_rebuild, plus a million generated inputs
to op_from_hex. It reports the first differing input.

The smaller focused suite exercises checked copies, builder retries,
private state, callback order, footprints, probe capacity and SHA. It
runs on native O3, ASan/UBSan, Pilot and wasm32. Only this suite runs
on wasm32. The harness reserves one persistent 24,900-byte region in
a separate wasm memory page and lends it to each generated test.
The generator has separate positive and negative cases.
Mutations run against frozen answers. Two audit controls and any focused
survivor also face a native replay of the complete binary stream.
The shim has separate integration controls for ID, effect, diff and copy.
The entry controls inventory all 13 Rust-to-K calls, run a named test
with normal K results and repeat it with just one result corrupted.
An omitted entry or a test accepting a corrupted value fails the gate.
A compile error alone cannot
kill a runtime mutant. The allocation mutation specifically requires
the compiler to reject the inserted allocation.

The agent sweep runs after regenerating the Rust streams. Its fast
stage builds the copy's K and runs frozen tests. Survivors replay the
full native stream on the same image. The gate verifies the compiler
pin and the hashes of the inputs and results in oracle/agent-sweep.json.
The earlier [base and receipt sample](oracle/seed-refresh.tsv) on
3214567e and [Round 2 sample](oracle/seed-results.tsv) on 378c10b8
are historical. See mutation-survivors.tsv for equivalent changes.

```bash
. ./env.sh
OP_FILE=agent.lsrk kmutate agent.lsrk --root "$PWD" --jobs 2 --max 40 \
    --fast 'python3 oracle/seed.py' --run 'python3 oracle/seed-stream.py' \
    --out "$S/agent-round3.tsv"
```

The build-script samples use oracle/seed-codegen.py. Run this only
for the changed file, setting file to schema.lsrk or emit.lsrk. Keep the
TSV under oracle/ with the corresponding sweep manifest. A survival
requires a regression test or an equivalence reason before publication.

```bash
. ./env.sh
file=emit.lsrk
OP_FILE="$file" kmutate "$file" --root "$PWD" --jobs 2 --max 40 \
    --fast 'python3 oracle/seed-codegen.py' \
    --run 'python3 oracle/seed-codegen.py --full' \
    --out "$S/${file%.lsrk}-sweep.tsv"
```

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
  writes files. op_codegen orders the schema sections and instruction
  members for validation, hashes the original bytes and emits the
  complete operation.rs. It sorts map keys in Rust order. It uses the
  table's field order and wire types to generate declarations, read arms,
  bindings and write arms. The comparison also runs Cargo's original
  build script on changed tags, fields, enum names and JSON member order.
  Output buffers are private until K publishes all three lengths.
  build.rs remains partial for schemas outside the 8 KiB EXOP grammar,
  including different magic, header layouts and storage capacities.
  The host supplies the Cargo paths and performs file I/O.
- Form bytes start at zero. Cache word zero gives the count, followed
  by up to 96 u32 offsets. A cache may only accompany its checked bytes.
  op_describe also fills the typed view used by the adapter. The public
  op_call entry trusts the checked packet and matching cache. Keep both
  unchanged across callbacks. Use op_execute for untrusted packets.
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
  a snapshot error. Check the low byte for an indexed refusal. For
  example, op_append returns 0x113 when the first instruction cannot
  fit after the header. Requests 22 and 23 suspend for a key or field.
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
  Pass requests=false for a packed snapshot. In host mode two extra
  progress words supply both lengths. Status 24 requests the next form.
  op_diff returns 23 for a borrowed field and 25 at end of iteration.
  Call it only with a published evaluation or the shim's private loans.

## Host boundary and accounting

The adapter constructs a disposable Cargo overlay. Tests and the dependent
come from the reference. The overlay retains Rust types, borrowed views,
iterator formatting, the builder Vec and conversions between Rust enums
and ABI words. K selects the next candidate, enforces capacity and
publishes the entry. Rust services requests and converts the entry into
ProbeEntry. op_diff selects the next proposal, asks for its old field
and returns handles to both loans. op_checked validates and fills the
owned copy before op_describe builds the typed view. Each Reads callback
runs once. K replays the saved prefix on resumption. Only compiler-generated
FFI bindings get the unsafe-code lint exception.

The adapter restarts evaluation for each callback. With eight key
reads, 39 field checks and one set, the Linux auditor measured 7.42 s
through the adapter versus 0.115 s in Rust at 1 MiB and 109.6 s versus
2.03 s at 16 MiB. Those single samples on a loaded host give 64× and
54× slowdowns. The packed rename measurement excludes callback replay
and staging. Keep shipping Rust.

The packed entry point validates every supplied row, even an unread one.
A form size past the pool gives header status 3. The 32-bit byte pool
must fit in u32. The shim checks this before copying and panics with a
specific ABI error if a borrowed pool is unrepresentable. The typed Rust
interface has no matching transport error. It can allocate extra staging
space for large valid inputs. Tests outside the small Pilot frame format
compare 1 MiB keys, fields and arguments, a 64 MiB argument and 300
arguments natively.

The 1,938 top-level K lines include the 76-line bridge and 45 generated
constants. Base snapshot 007 supplies hex and UTF-8 in vendor/base
(318 lines). The test build keeps the base helpers private. The shared
module includes just the five helpers it needs and the hex alphabet.
The 1,301 lines in shared/operation.lsrk are generated copies and do
not add coverage. The build checks both source and signature drift.

Scaffolding by physical lines, excluding generated bindings, comprises
4,220 lines directly under oracle/ (including committed vectors and
mutation results), 1,175 in oracle/adapter/, 296 in tests/, 26 in
table.c and 93 in shell scripts including shared/runtime.sh.
Scaffolding does not count as ported Rust.
