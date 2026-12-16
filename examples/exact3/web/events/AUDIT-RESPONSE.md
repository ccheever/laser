# Web events audit response

The independent review confirmed four complete source files at rung 2.
It found an accepted Rust substitution and gaps in the evidence and
ownership boundary. It reported no wrong production answer. The
assigned paths and classifications are in [coverage.csv](coverage.csv).

## F1. Gate rung 2 independently

Run `./check.sh rung2` for an independent check including the mutation
sweep and original-versus-adapter comparisons. The default
`./check.sh check` also runs the unmodified package and dependent.
A completed package gate with failures exits 3. A failed assertion,
incomplete run or unresolved mutant exits 1. A successful gate exits 0.
The JSON records which gates finished. A failed suite cannot disappear
behind a successful differential check.

`./check.sh rung2-report` and `./check.sh report` check the saved
checkpoints without rebuilding. They check the host, compiler, Rust pin,
rustc and a fingerprint covering the K, bindings, adapters, drivers,
replay and vectors. Reports require all eight successful adapter
traces, two refusal traces and rejection of the original substitution.
The direct comparison rejected all eight
early returns and the byte-identical substitution, and compared one
million generated route plans.

The independent command exited 0 in a separate archive of d469cdc26
with the group's committed inputs and its required siblings. After the
provider import fix I repeated it with the two updated driver files from
1f11d265a. The second run also exited 0. RUST_TREE
named the pinned checkout explicitly. LANE_ROOT and EXACT3_BASE were
unset. The build used private copies of the Cargo cache and staged
Rust workspaces, a separate K cache and no installed substitutes.
The same-host checkpoint report also exited 0.
The rung 2 data agreed apart from elapsed times. After the next merge
[rung2.json](rung2.json) recorded another successful independent run
with the updated census provider. The six copies match snapshot 007
without edits. Removing only the
install trace in a disposable copy caused exit 1 with the missing
entry named.

## F2. Refuse the Rust result when K was skipped

The direct test puts the unchanged Rust module and the adapter side by
side. The binding recorder keeps a thread-local set only for the current
comparison. The test checks the required call names for that entry.
Neither the reference nor a preceding adapter call can satisfy it.
There is no recorder in the timed build.

The audit's substitution now runs as `EVENT_BYPASS=rust.install`.
It calls the original Rust install function. The byte comparison
succeeds, then the missing call to `web_events_install` must fail the
test with that exact message. The driver also tries the eight earlier
default returns. See [direct.json](direct.json) for the observed names.

## F3. Write policy number refusals in K

The first negative-zero test failed on optimized native, ASan/UBSan,
Pilot and wasm32 when the old reader was handed binary data. The
adapter now passes little-endian u64, i64 or binary64 payloads from
the existing manifest Value. K checks the eight-byte width, decodes
the bits, applies the u16 limit and emits digits through the vendored
base number writers. No adapter converts a number to text.

The replay tests seven, eight and nine bytes, both sides of 65535
and exact negative-zero text. Harvest records original policy results
including the smallest subnormal, largest finite binary64, signed
minimum, unsigned maximum, decimal exponents and nested numeric errors.
One million inputs per schema matched the original Rust derives.
Another million checked numeric messages with 250,000 unsigned integers,
250,000 negative integers and 500,000 finite binary64 values. JSON excludes non-finite numbers. The separate range probe treats
NaNs by class.

## F4. Verify the group in the lead assembly

`python3 -B oracle/join_check.py` runs the lead assembler on events,
the small lead subset, the lead's unheld groups and the full crate
with and without events. The old duplicate NumWidth is resolved in
the merged assembler. The [assembly report](join.json) gives the
current sources and controls. On 549c1a092f the smaller assembly of
embed, sanitize, facts and events passed both targets. The full join
fails on the images import. Both the complete header and the header
excluding events select the identical vendored file for a function
declared in images/paths.lsrk. The [isolated probe](import-control.json)
reproduces the missing cl_text diagnostic with no events source.
See NOTES.md for the requested provider correction. No sibling source
was edited.

## Further partial work

K now folds one target at a time into WebEventsFocus, owns the literal
fallback decision, merges sparse route arms with scoped overrides,
decides whether to request a gesture at release sites and writes the
event arity error. The command scans use a shared K traversal with
three named predicates. The Rust owner still provides live expressions,
snapshot and active-walk queries and commits results to the publisher.
The named K callbacks cannot capture the build's Rust scope. These
changes leave all four partial source rows open.


## Build and retest notes

The first linked run after a stock dependency warm-up reused Cargo's
stock script and failed to locate event_bindings. The output remains in
[the build log](oracle/failures/update6-stock-build-script.txt).
A second failure loaded the census group's repro.py from its import
path. The driver now loads only stage_records by path. See the
[import failure](oracle/failures/update6-provider-import.txt).

The provider example originally imported the same base number
writers from both windows and events. The group now coalesces the
imports in both example joins. All eight provider examples passed on
optimized native, ASan/UBSan, Pilot and wasm32 after the fix.
See the [initial failure](oracle/failures/update6-provider-numbers.txt).

The linked package now declares a distinct build-script target. Its
unmodified unit test executable built with the warmed target directory.
All test changes are in the private harness or replay. The pinned Rust
tree and original package test inputs remain unchanged.

## Additional mutations

The new tests distinguish an absent ink binding before and after ink
is enabled, an unknown Each count from a large known one, the focus
helper's success flag, and a malformed UTF-8 key beside arbitrary
numeric bytes. The shortcut tests now reach list validation with a
valid value table. They separately check the item tag, a non-list slot,
an unaligned offset containing the list tag and the exact end offset.
The previous numeric item had an invalid width and was rejected by the
outer guard before the index checks ran.

The retained sweep records a compiler pin, projected input hash and
result table hash per implementation file. An edit to the K file, an
affected replay test, a reachable helper or the wasm runner invalidates
that measurement. The 18 sweeps recorded 696 faults. The final
measurements show 687 rejected, nine equivalent and no timeouts.
Each equivalent survivor has its own row in
[the ledger](mutation-survivors.tsv).

## Final gates

The default check and the combined report both exited 3. The linked
publisher recorded 1,041 passes, 43 failures and 250 ignored tests.
The dependent recorded 86 passes, five failures and 21 ignored tests.
Stock Rust reproduced every failed name and panic location, including
the four assigned failures. The assigned output matched on 89
publication lines and on draft.raw at 7,138 bytes versus a 6,916-byte
limit. The command tests passed 9 of 9 and native controls 49 of 49.

The package run began before the census and base snapshot merge. The
later independent run refreshed the affected checks. The combined
report verifies both input pins, host, rustc and source fingerprint
before using those checkpoints. All six vendored files were already
identical to snapshot 007. The K library and linked adapters used by
the package run were unchanged. No integration promotion follows from
matching stock failures. See [REPORT.md](REPORT.md) for the remaining
provider and test gaps and [evidence.json](evidence.json) for the gates.
