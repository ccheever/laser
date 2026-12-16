# Publication audit, second review

The audited revision was aa4e82d684. This response covers the second
report. The first response remains in that revision. All three source
paths remain partial at rung 2. Five test files remain untouched at
rung 0. Shipping Rust stays in place. No sibling or Rust source was edited.

## F1. Cargo output on Linux

oracle/results.py locates the libtest header and summary and checks their
counts. It checks Cargo errors outside the test run and compares each
failure block with the stock run, including text from child processes.
The two Bun missing-binding messages from the audit now pass inside
matching failure blocks. Twelve negative controls include a build error,
a missing Cargo failure trailer and changes to diagnostics, counts or
exit status. The live run is on macOS. The Linux messages were replayed
as test output. Four mixed web suites passed 506 tests with 134
ignored. Stock and mixed routes each exited 101 with 86 passed, five
failed and 21 ignored. All five diagnostic hashes matched. Matching
failures do not confer rung 3.

## F2. Rust answers in a forwarding adapter

oracle/bypass.py checks the adapter call inventory and runs 29 bindings
individually. The generated crate and file adapter reference 25 of
these, including the five new build wrappers. The other four probes
exercise the standalone tag, script, identity and keyed module helpers. Each control first has to
pass normally. A default return must cause an assertion failure. A
changed successful K return must reach its consumer. A second build
uses the Rust comparison result instead and has to fail that last test.
See scale.json for the two lists.

The four map probes flip a byte of the first key in the successful K
output and check the entire decoded map. In the negative control for
missing, oracle/rust_missing.rs calls the forwarding function and then
returns Rust's own lazy 404 entry. This reproduces the auditor's bypass
even when the K call still happens. For several other bindings the
comparison is at the helper boundary. These probes do not establish
whole-program execution of every branch in the Cargo suites.

## F3. Sweep provenance

Only files.lsrk changed. Its 40 seeded edits are in file-sweep.tsv.
The two-job sweep used the fixed file vectors on Wasm first and the
three-arm unit replay on the six survivors. Thirty-four faults were
refused at the first stage. Among them, deleting rows.pop left a
nonadvancing loop stopped by the Wasm runner deadline. Three survivors
are explained in mutation-survivors.tsv. The remaining three now fail
a new case each in oracle/files.lsrk. Run
`python3 -B oracle/file_regressions.py` to replay the unmodified unit and
the same three edits. The changed cases cover a page overriding a table
named routes.json, malformed tab input and an invalid provenance key.

mutations.json records separate SHA-256 values for the source, local K
and order, tests and vectors, scripts, shared inputs, vendor and compiler
pin. The sweep and post-regression vector hashes are distinct.
oracle/mutation_inputs.py verifies the checkout and the sampled report
without seeding further faults. A separate scratch check rejected edits to the K, tests,
vectors, runner, shared module, sampled report, vendor and pin.
The 12 older samples retain their own
compiler pins. Their initial hashes were reconstructed from the named
revisions and the source bytes were checked against this checkout.
Contemporaneous hashes of those runs were unavailable. They remain
historical observations and confer no fresh sweep credit.

## F4. Joined sources

oracle/joined.py reran the lead assembler and checked 70 sources in 13
modules. joined.json records the resulting digest with the changed K.
The isolated build also checked every vendored base file against 007.

## F5. Escaping and script placement

Before the rewrite, both FD and FE passed the six old tests. After
adding the two cases, each mutation failed one of seven tests. A
nonempty document must begin with its original body immediately followed
by the script. Both the URL and path in a snapshot contain every C0
control. Native Rust checks the exact-size K loan before the resizing
adapter, then compares the decoded value against serde_json. K and Wasm
also check the escaped bytes. The million-case generator now varies
page and route counts, repeated keys and collisions with reserved paths.

## F6. Reverse pages

K indexes borrowed frames as shared WebFile rows. It skips sorting
strictly ascending input. Otherwise a stable merge sort and compaction
keep the last occurrence. Assets, the table and pages merge in order.
The sole remaining shared insertion appends strictly ascending scripted
names. The native comparison verifies 65,536 descending pages and every
name. The eleven paired samples in file-cost.json show a reverse median
of 131.38 ms at that size against Rust's 10.00 ms. See research.md for
the input sizes, uncertainty and memory. No parity claim follows.

## F7. Large documents

The old native library returned −4 on the new 700 MiB tab case. K now
copies the original body once from the input to the output, writes the
script and ending to the free tail, then sets the framed length. Both
the direct call and the file adapter matched Rust at 256, 700, 1,000,
1,300, 1,500, 2,048 and 4,095 MiB. The normal comparison runs the direct
700 MiB case.
The flat input and result must each fit the binding's u32 length.
The adapter still pays for both flat buffers and Rust map storage.

## Further work on partial rows

The mixed build now calls K for build_unmeasured, build_recorded,
build_recorded_with_measure, build_with_cold_entries and
build_with_page_drawer_for_lab. oracle/dispatch.rs compares the actual
forwarding module with the five original Rust bodies on 44 combinations
through the build_for boundary. The typed compiler, caches, generation
of settled pages and assets, sibling transforms, host completions and
receipt construction still prevent a complete publication. See
coverage.csv and NOTES.md for the remaining boundaries.
