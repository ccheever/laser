# History audit response

The unmodified group check passed on Linux with compiler 2f0700f0.
The six paths occur once each in the port ledgers. The example remains
complete and the other five paths remain partial. No stale base entry
applies here. The copied wire provider matches game/data byte for byte.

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
