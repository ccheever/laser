# Response to the independent Ibex audit

The auditor found two gaps in evidence for the reply writer and no
wrong result in the unmodified K. [Coverage](coverage.csv) still credits
one complete source, its replayed test file and twelve partial sources.
The remaining seventeen test files run in Rust and lack full K replay.
The [run record](evidence.json) separates these claims from the tests
that exercise a mixture of Rust and K.

## F1. Does the adapter use the returned answer?

The former call markers would accept a writer that called both bindings
and then published the Rust result. The complete source now has a
second check. After the unchanged suites, [observe.py](oracle/observe.py)
inserts [test-only hooks](oracle/challenge.rs) just after the native
status check. [The probe](oracle/publication.rs) checks both Latin-1
and UTF-16 with a prefix in the destination. It changes a reservation
to zero, changes a frame tag, shortens the returned extent and changes
the write result to zero. It requires the altered bytes, truncation or
exact refusal and preservation of the prefix, as applicable.

The negative control really calls both symbols, discards the results
and runs the original Rust methods under fresh names. Its ordinary
answer agrees. Every perturbed answer must fail the same comparison.
The gate records matches, rejected discards and exposed traps under
`rung3.publication`. It separately rejects a passing Rust-only run
and an omission of each required symbol. The latter check establishes
reachability for partial paths. Only the complete writer has the
additional publication challenge.

## F2. UTF-16 blocks with bit 7 set

The differential now starts with forty copies of U+00E9. With the
audited M1 mask, the new assertion failed at limit 256. K returned
end 45 and reservation 45. Stock Rust returned 85 and 125. Restoring
the original K passed. [compare_blocks](oracle/generated.rs) also
tries every unit U+007F through U+0100 in all positions together and
in each single position of an eight-unit block. Each input runs with
a generous limit, an exact fit and one byte too little. The check
compares extents, reservation, bytes, untouched suffix and refusal.
These cases are additional to the million strings in each encoding.
The [K replay](oracle/replay.lsrk) and the directed mask mutation
exercise the block path independently.

## F3. Reproducing native execution

The auditor's LLD 21 rejected the macOS SDK and the alternate SDK run
stalled in the sanitizer arm. This run used the environment's Homebrew
LLD 22.1.8 on macOS arm64 without an SDK override. The gate requires
optimized native, ASan/UBSan and Pilot on every replay, plus Node Wasm.
Each directed change needs a common failed test on all three Laser
arms and successful execution of the native runners. A failed link or
timeout cannot meet that requirement. The original Ibex and dependent
Android session suites run afterward. See the host, commands and
results in [evidence.json](evidence.json). LLD 21 and Linux remain
unverified here.

## F4. Snapshot identity

Corrected the label from 002 to 006. The two vendor files already
matched 006 byte for byte. [deps.py](oracle/deps.py) now checks the
label as well as every vendored base file against the newest numbered
snapshot before building. It prints and records each match.

## F5. Traps and ordinary refusals

The injected error reproduced the old failure with
`adapter hid a native trap: Err(Fault(MemoryLimitExceeded { limit_bytes: 64 }))`.
The [adapter](oracle/adapter/strings.rs) now reports a binding error
as a panic with its original trap kind and rolls back the output tail.
A zero result still means the ordinary public refusal. A slice longer
than u32 can represent already exceeds the wire maximum even at the
shortest possible encoding, so it is refused before ABI conversion.
The publication test injects overflow at reservation and bounds failure
at write for both encodings. It catches each panic, checks its kind
and checks the previous prefix.

## F6. Wasm availability

The gate queries `wasm-ld --version`, links with a 1 MiB stack and
runs every replay with Node. Additional Wasm checks exercise the
Latin-1 output cap, the list reader with payloads around 64 MiB, and
mutable record rows with short and exact backing. A missing linker
or a failed assertion stops the run.

## Samples and scope

Run `python3 oracle/audit_faults.py` to replay M1–M12 separately.
[The results](oracle/audit-faults.tsv) name a failing Wasm test for
every edit. M4 starts with a nonzero high length byte. The other
network mutations cover IPv4 and IPv6 boundaries, hop count,
sensitive fields and POST rewriting. The auditor's exhaustive IP
sweeps were independent of these local checks.

The [reproduction guide](README.md) describes the wider per-file
mutation sample, [equivalences](mutation-survivors.tsv) and current
ownership. The [dependency witnesses](repro/README.md) identify where
each partial path still needs Rust.

The update 6 sample covers all 17 implementation files. Of 680
seeded edits, 658 were refused immediately, eight more failed
[new tests](oracle/audit-rechecked.tsv) and fourteen preserve the
answer for the stated reasons. No completed sample timed out.
One earlier run on the superseded insertion loop stalled after a
decrement became zero. It is excluded. Rewrote the shift as a
bounded loop and reran all 40 edits for that file. The historical
58 non-equivalent survivors also failed named tests on update 6.

## Final verification

The exported crate and base snapshots at ed62bc4aa passed the
build with RUST_TREE unset and the full check. All 369 exported
files retained their contents and metadata. The two joins matched.
The checker reported 1,157 approved sites and 584 residual checks
on each target. All 25 harvest tests passed. The 17 replays passed
555 tests per mode and refused 142 directed edits. The nine generated
tests compared 14,224,128 outcomes plus 3,537 UTF-16 block cases.

The unchanged Ibex and Android suites passed 170 and 41 tests
respectively. One SDK bundle test and one JVM test were ignored
upstream. The suites reached 89 symbols and seven supplemental tests
raised the union to 96. Every single-symbol omission failed validation.
The writer check recorded 12 matches, eight rejected discards and
four exposed traps. The five passing stock writer tests alone were
rejected with zero K calls. These results apply to the named partial
paths and the complete writer on this host.
