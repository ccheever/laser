# CLI shared modules

The field and method contracts are in [EXPORTS.md](../EXPORTS.md).
The K modules are siblings in the joined build. The admission client
imports the same modules in isolation.

Run `./shared/check.sh` from the CLI root. It runs the importing tests
on optimized native, sanitized native and Pilot, checks Lean results
for native and wasm32, and executes the release Wasm client in Node.

To repeat a sweep, substitute the implementation basename for FILE.

```sh
kmutate shared/FILE.lsrk --root . --jobs 1 --max 40 --timeout 600 \
  --run '"$LASER" test shared/admission_tests.lsrk --json'
```

The first context run missed a disabled value.prop branch. Its test
now checks both the route and suffix. The rerun refused all 40 faults.
The first range run missed equal source replacement, parent ordering
against a punctuation name, the final source tie breaker, and partial
file rows. A malformed row initially also failed because it removed the
last referenced source. The final case references only the first source
so it isolates the shape check.
The final range sweep rejected all 40 seeded faults without a timeout.

For receipt.lsrk use receipt_tests.lsrk in the sweep command.
Five tests cover ambiguous projections, syntax and trailing errors,
exact capacities, tags and both packet formats. The first sweep
left two equivalent header comparisons. The expanded document
sweep refused 39 of 40. See ../mutation-survivors.tsv. The client
contains only two forwarding calls and had zero possible mutations.
The linked adapter controls are in ../release/receipt-comparison.json.

For host_pack.lsrk use host_pack_tests.lsrk. After two initial
state mutations survived, the test began checking the entire
initial selection. All 40 changes were then rejected. The release
client refused 36 of 40. See ../mutation-survivors.tsv.

For build_options.lsrk use build_options_tests.lsrk. The shared
sweep refused all 40 changes. The release client refused 38. The two
other changes toggle escaping of fixed ASCII names. See the ledger.

For step_output.lsrk use step_output_tests.lsrk. Of 38 changes,
30 were rejected normally, one loop failed to progress and seven
were equivalent under the contract. The automatic log labels the
manually stopped loop as refused. See ../release/research.md.

For sign_bundle.lsrk use sign_bundle_tests.lsrk. The release/sign.lsrk
sweep runs python3 -B release/oracle/sign_sample.py. Its C probe lends
a read-only virtual region and supplies request zero. The operation
inspects its length without accessing the region's contents.

Run android_staging_tests.lsrk for the shared state. From the
CLI root use python3 -B release/oracle/android_sample.py for
the focused client sweep. It borrows the unchanged hash, copy,
quote and packet functions and executes the optimized Wasm ABI.

The builder_stderr_tests.lsrk importer exercises byte boundaries,
empty lines, CRLF, truncation and short destinations. Run the client
sweep against ./release/check.sh sample at the CLI root.

Use migration_files_tests.lsrk for append and lookup. Run
./release/check.sh sample at the CLI root for the Wasm client.
Both zero-capacity and exact-capacity loans are legal.

Use admission_sites_tests.lsrk to check insertion, capacities,
ordering, lookup, duplicates and empty sets. Run ./admission/check.sh
sample to mutate admission/site_map.lsrk with the Wasm client.

The admission_guidance_tests.lsrk importer checks response shape,
retry and absent guidance. Run python3 -B admission/oracle/guidance_sample.py
at the CLI root for the client sweep. It links the same host provider
and executes all 288 captured inputs through Wasm.

The fix_file_tests.lsrk importer covers exact and short loans,
malformed lengths and appended records. Also run python3 -B
fix/oracle/file_name_sample.py for the full high-byte test. The
shared sweep runs both checks, the client sweep runs the latter.

fix_asked_tests.lsrk checks the pending request, exact capacity,
unchanged state on short buffers, malformed ordinals and a closed
list. fix/oracle/asked_sample.py also runs the Wasm client over
the 20 scheduling examples.

fix_item_tests.lsrk checks order, short completions, empty
lists and reasons, group bounds and exact-capacity publication.
The client sweep uses fix/oracle/item_sample.py.

fix_outcome_tests.lsrk covers storage and recovery after short loans,
all legal tag and reason pairs and empty skip details. The client
sweep uses fix/oracle/outcome_sample.py.

For reason storage, name both fix_reason.lsrk and fix_reason_tests.lsrk
in the test command. The first contains the private length prefix check.
For written storage use fix_written_tests.lsrk. The focused client
checks are fix/oracle/reason_sample.py and fix/oracle/written_sample.py.

fix_rows_tests.lsrk checks the four counters and nonempty row framing.
Use fix/oracle/projection_sample.py for the projection client sweep.

Use fix_controller_tests.lsrk for overlapping and missing ranges, empty
groups, stale completions and truncated packets. The client sweep uses
./fix/check.sh sample. There are no mutable operators in the wrappers.

The cross-group transfers in cli_transfers.lsrk are also tested
by ./check.sh join in two consumers. XcliCompilation,
XcliAdmissionLink and XcliMissingCount extend the published check
boundary without changing XcliAdmissionPlan or XcliRefusal.
The result records retain handles to the owning provider. They
carry no borrowed addresses across calls.

XcliTransferPage describes a segment of an invocation-owned stream.
XcliBufferError names the shape, field, error and parse failure for
a rejected overlay. Both are additive. See the field conventions in
[EXPORTS.md](../EXPORTS.md). The two-consumer check now covers all
21 transfers and their 86 fields.
