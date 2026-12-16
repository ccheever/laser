# Replaying the original group checks

From the hybrid directory, run `python3 oracle/standalone.py GROUP`
with the same environment as `./check.sh`. This runs one group's
check in a disposable copy and puts its receipt under
`$CARGO_TARGET_DIR/android_hybrid/standalone`. Run serially with
other hybrid checks sharing that target. The parent combined check
stages each group with the same function.

The field runner restores its original source timestamps after the
scratch copy. Keep its Cargo artifacts in the dedicated
`standalone-fields` target under the configured target directory.
This prevents Cargo from reusing a joined build script that links the
effects libraries when the field runner expects a plain Rust harvest.

Seven standalone checks bind their mutation results to entire driver
files. Parent-only bookkeeping and adapter updates changed those
digests. Invoking a child script directly in the parent checkout can
therefore reject the archived graph or trigger another sweep. Keep
the original child scripts, mutation guards and results intact.

* The snapshots of check.py, combined.py, integration.py and GROUPS.tsv
  are from the crate at 9103dc16d5. All seven use the historical
  check.py. All except fields use the historical combined.py. Only
  flight uses the historical integration.py and staffing columns.
* Effects includes the entire shared directory in its digest.
  Its four historical support files are from 69dda84559.
  The entries in effects-shared.txt were added later and are omitted
  only in the effects test copy. These include the segmented queue
  modules and their checks. Their complete tests run in the current
  parent.
* Before staging, compare all Python definitions other than the
  parent ledger, package runner and group dispatch. Check all names,
  paths and dependencies before selecting the flight staffing file.
  Reject references to any added queue files in the effects graph.
  Compose the standalone and applicable multi-group releases twice
  and require identical ordered inputs, K source and sibling modules.
  The original group digest checks must then pass as written.

The parent joined build, package tests and shared checks always use
current inputs. Remove a group's staging rule when its owner scopes
the receipt to the inputs its own check uses. If a consumed input
changes, resolve the difference with that owner before replaying.
