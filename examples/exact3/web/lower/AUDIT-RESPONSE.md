# Response to the independent web/lower audit

## F1 · Large concatenations

I ran both original helpers and both adapted helpers with a left operand
of 2,147,483,648 ASCII a bytes and a right operand of one b byte. Both
old adapters aborted on OverflowTrap. [The original output](oracle/overflow-before.txt)
records the two panics. The scratch allocation grew to 2^32 bytes,
one past the maximum ABI slice length.

The adapter now reserves space from the two operand lengths plus bounded
framing space. A retry stops growing at u32::MAX. Larger outputs travel in
UTF-8 pieces, with the K writer emitting the prefix, separator and suffix.
K checks both operands before reporting a short buffer. There is no Rust
copy of the formatting logic in the adapter.

The full check runs [the large case](oracle/large.rs) through the same
patched Rust helper module as integration and compares every byte with
the original Rust functions. The two outputs now match at 2,147,483,666
bytes for concat_fits and 2,147,483,668 for checked_concat. See
`rung2.two_gib` in [evidence.json](evidence.json). The probe also forces
four-byte chunks, including multibyte characters and empty operands.
[The K tests](oracle/chunk_cases.lsrk) cover fragmented output, short
buffers, invalid bytes and propagation of an earlier failure.

I capped growth in the partial adapters for plan walks, scalar folds,
derive facts, mapped expressions and publication workspaces as well.
Packed plans and publication tables must still fit each ABI slice.
Only the two complete concat operations have a segmented transport.

## F2 · An adapter returning the Rust answer

The seeded Rust formatting fallback used to pass because the list of
probed bindings shrank to 29. In a scratch copy, both `./check.sh probe`
and `./check.sh check` now exit 1 before a build, identifying the missing
web_concat_fits. See [the reproduction](oracle/bypass-before-after.txt).

[The manifest](oracle/entries.tsv) retains all 30 original entries and
adds web_lower_concat_chunk. Every entry must have a coverage row, an
owning K file with the declaration, a matching adapter call and an
independent dispatch test. Adapter text can invalidate the manifest but
cannot determine which controls run.

The [probe](oracle/probe.py) instruments the generated Rust bindings in
scratch. For each entry [dispatch.rs](oracle/dispatch.rs) arms an
observation for that call only. It checks the answer against Rust
functions, harvested vectors or fixed results for the small projections
in partial rows. A correct Rust substitution with no K call must exit 92
with that entry's name. Separately, a disabled binding and a changed
result after a successful K call must each fail with their own marker.
All 31 entries refused all three controls. The probe also matched 387
vectors. [The recorded lists](oracle/probe.json) identify every entry.

## F4 · Mutation evidence and A11

I swept expr_calls and expr_helpers with compiler
`3214567e49a7c269f30b969994aa3e2fde1541a2`. Each invocation uses one
job and at most 40 faults. The fast command joins the staged K in the
mutated copy and calls the selected replay tests in order with
`laser run`, stopping on the first false result. The full command runs
`laser test --json` on that slice. Both commands must pass on a clean
copy. No stage regenerates Rust answers during a sweep.

Both the full replay and the call sweep load
[the unknown-tag test](oracle/unknown.lsrk). It checks the last valid
tag and every unknown byte. The directed A11 change from f>62 to f>63
is part of the regular seed run. The first helper pass found two more
survivors. I added the negative-position test and repeated just the
helper sweep. A successful right-hand chunk always writes at least the
comma and closing suffix, so changing the negative test to include zero
has no effect. For audit A8 the capacity guard bounds pos + s.len by the
u32 destination length. Checked and wrapping i64 addition agree.
See [the first pass](oracle/audit-first-pass.txt) and
[the equivalences](mutation-survivors.tsv).

[The sweep index](oracle/audit.json) hashes the compiler pin, selected
tests and vector answers, implementation and joined sources, shared
types, file map, staged base files, order and replay and staging scripts.
It separately hashes each report. The other 21 files retain their original
compiler pins, input hashes and reports under the coordinator's exception.
Their additional reuse hashes freeze the current inputs at retained_at_pin.
They do not certify a historical run on a different compiler. A later
change to a dependency or pin invalidates reuse. Run
`python3 -B oracle/gates.py` to exercise the cache and parity rejection
conditions against a completed run.

The final call sweep refused 40 of 40 and the final helper sweep
refused 39 of 40. There were no timeouts. Across the 23 reports,
269 of 280 sampled faults were refused and 11 were equivalent. A8 is
listed separately from those sampled faults. The three-arm replay with
RUST_TREE unset passed all 817 tests. Both target builds recorded 2,504
Lean approvals and 1,318 residual checks.

## G1 · Integration and controls

The full command now invokes the same failure-name comparison as
`./check.sh parity`. It preserves every batch status, failure log and
ignored count. It rejects both missing and extra names, missing results
and inconsistent exits. The web control combines the lead's stock report
and the local unmodified publication tests. Routes has its own full stock
run. The temporary directory is resolved physically before testing to
avoid exposing a symlink ancestor to the world bundle test.

## Vendored dependencies

The seven files in vendor/base/006 match snapshot 007 byte for byte.
The staging check resolves the newest snapshot and compares contents.
It also compares the plan, engine, derives and active code with their
providers. No stale base copy was listed for this group.
