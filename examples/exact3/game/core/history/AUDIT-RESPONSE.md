# History audit response

## Round 2 on 3214567e

The audit compared the integrated revision 03cc742837. The current
adapter also includes the two live scalar codec calls and streamed
text. The original complete example remains complete. The other
five paths retain their explicit partial status in coverage.csv.

The full Linux run passed. All 237 comparisons passed on the three
test paths and Wasm, and the direct imports passed the same 237 cases.
All 53 seeded faults and 23 native bypasses were refused. In particular,
fault46.log records failures for test_gc_history_3, 4 and 5 on all
three paths. The original Core suite passed 887 with 19 ignored.
Drift passed 16. The Content Wasm probe and all 26 example results
matched. The isolated Core archive reproduced the production source
without Rust. Changing one byte of the generated bridge then failed
the build with `Core wire projection differs from current/wire.lsrk`.

### 1. Missing overlay call

The previous audit built its expected set from the installed Rust
source. oracle/adapter/entries.py now pins call counts separately for
sim.rs, checkpoints.rs and sim/types.rs. Both instrument and audit
check that contract. The main check compares completed bypass trials
with the same independent list and the example export. The check
removes each installed name in memory to confirm the guard fires,
then the native probe skips one actual call at a time. A dead call
cannot satisfy the completed-call mask.

I removed the Sim::confirm substitution from a scratch overlay. The
new check failed before the Rust suite with the following diagnostic.

```text
ValueError: sim.rs missing Counter({'gc_sim_confirm': 1}), unexpected Counter()
```

### 2. Game Data provider drift

The old copy predates wide diagnostic offsets and stack-backed field
traversal. The upstream file at vendor/game/data/current/wire.lsrk
now matches game/data/wire.lsrk. oracle/wire.py checks that match and
regenerates the expected Core bridge in memory on every check. It
compares all bytes of the generated file as well. History uses the
upstream wide formatter and the lead's gd_traverse. The Core generator,
shared scalar codec and Saves still require the earlier names and
parameter lists at vendor/game/data/wire.lsrk. See NOTES.md for the
remaining coordinated ABI change. No History base vendor appears in
STALE-BASE.tsv. The combined check verifies the lead's Base providers.

### 3. Swapped tag 3 operands

The original 4 and 4 case now has three unequal companions, including
the exact values 7771623755017703449 and 16941810153312736505 from the
review. The Rust recorder supplies every expected byte. With A3 applied
to K, Pilot passed all 208 previous primary cases and then failed
test_gc_history_3 with the refreshed vectors. A3 is also a mandatory
mutation in the full check. The replay compares whole and segmented
text on the same Rust observations.

### 4. Native lengths past the u32 ABI

I reproduced OverflowTrap on Identity, Signed and PressLimit with a
4 GiB input. The fixed-size adapter now lends the maximum meaningful
prefix and one trailing byte. K still decides errors and offsets.
Text is streamed into the formatter through gc_history_display_piece.
The formatter need never hold the whole rendered value or sum it in u32.
The original single-buffer entry still signals insufficient room
with GD_NONE. oracle/large.rs checks 2^32−1 and 2^32 input bytes,
including the six scalar types. For a 4 GiB action the Rust and K
streams matched on all 4,294,967,382 bytes. The sink records the
position and value of each non-NUL byte plus total length.

### 5. Host-dependent checks

When SDKROOT is unset on Darwin, oracle/sdk.py links a small native
test against the selected SDK and falls back to installed sibling
SDKs. Explicit SDKROOT takes precedence. Cargo uses --no-fail-fast.
On test failure oracle/adapter/suites.py reruns the package on the
untouched reference with an independent target directory. It compares
the complete list of failed names and pass and ignore counts. Only
matching stock failures can be reported as such. A missing result,
a crash or build error fails the check. No test name is skipped.
Evidence records Bun, the selected SDK and any actual stock failures.

I exercised SDK fallback and matching and mismatched failure sets with
simulated host results. The actual runs here used Linux. The auditor's
macOS 27.2 link and Bun 1.4.2 environment was unavailable.

### Additional checks

A check of the original unpaused_steps found a state difference on
checked overflow. After taking u64::MAX from an unpaused backlog,
adding one panicked and left zero in Rust. K previously retained the
backlog. The adapter now commits the K state before raising the error.
The paused case still retains the previous value. The comparison runs
24 combinations under each of four independent debug and overflow
settings. It also checks tick publication and fork charges. The pinned
game workspace enables overflow checks in both profiles.

oracle/audit-sweep.json identifies the current 818 trials by file,
compiler, joined Pilot input, vectors and vendor hashes. Of those,
808 were refused and 10 had equivalent results. No trial timed out.
The first pass exposed an untested code 2 with a wide unused second
operand. The new test passes 2^32 there and rejects the changed guard.
The unchanged files retain the earlier sweep records in research.md.

## Earlier review on 2f0700f0

The following notes describe the earlier revisions and their counts.

## 1. Python 3.9 replay

Both readers now check the exact field count in named_args before
calling plain zip. The old call raised TypeError on the reviewer's
Python. I reproduced that keyword failure with a positional-only zip
replacement and reran both generators with it. Both accepted their
frozen vectors and rejected short and long rows. All oracle Python
sources parse with the 3.9 grammar. I had no macOS or Python 3.9
runtime here.

## 2. Restore exhaustion

The serial test checks the final available serial, an exhausted serial
on a cross-view restore, and a same-view restore without an allocation.
The revision test checks the final increment and refusal at u64::MAX.
They check the old owner, pins and restore state. The first two seeded
faults in the default check remove the exact lines from M11 and M12.
The serial test then fails with Ok(0) and the revision test traps on
18446744073709551616. Both pass unmutated.

The first sweep left 151 of 1,339 changes passing. Added tests cover
root order, alias rollback, late failures, delivery, time limits, and
advance interruption. The Player guard also now rejects 256 directly
in K and accepts 255. Running bash oracle/sweep.sh on these six files
left 11 of 1,344 passing and no timeout. All 453 checkpoint changes
were nonpassing. The sweep runs checked Pilot on the mutated join
against both frozen vector sets and private tests. Nonpassing includes
compiler rejections. See mutation-survivors.tsv for the individual
equivalences. The full check separately runs the native and Wasm arms.

## 3. Content diagnostics

The adapter selects the fragment code on release wasm32 and the full
Display text elsewhere. The former to_string call failed there with
E0599. The check builds the real wasm32 Fragment when that Rust target
is installed, extracts the adapter arm and renderer and links the probe
to the production K Wasm export. E0494 matched the Rust code here.
The result or the missing target is recorded in evidence.json.
The provider still owns the fragment. The K renderer owns the refusal.

The source hash includes sibling providers. Regenerating evidence on
the merged tree captures their current declarations.

## After the audit

Commit f008394a3 holds the requested Update 3 rerun. The coordinator
then published 9d7587d8. The new receipt includes detached load, the
same two restore regressions, the release Wasm content comparison and
all 19 rejected bypasses. The primary replay grew to 184 cases, plus
13 edge cases. The default check now rejects 35 targeted mutations.
The new file added 161 possible sweep changes. Two are equivalent,
bringing the total to 13 documented changes among 1,505.

Standalone Rust links now explicitly disable release LTO. The game
workspace already had that behavior here. The exact-game-core rlib
retained the same SHA-256 after rebuilding with the explicit setting.
The clean archive build needed only committed K and its providers,
with no Exact3 checkout or pre-existing compiler cache.
