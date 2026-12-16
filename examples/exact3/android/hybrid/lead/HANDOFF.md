# Fields group handoff to the Android hybrid lead

The integration baseline is `9103dc16d5`. The identifiers below refer
to this branch before the ownership correction. They are references
for selected changes. Several commits also contain superseded work.
To inspect the exact changes for a named path, run this from the
crate directory, replacing the final argument with the desired path.

```sh
git diff 9103dc16d5 f97f1b64db -- oracle/integration.py
```

## Required when integrating fields

1. Retire the two rows in the crate's `coverage.csv`. These are its
   only rows at the baseline. Use `lead/coverage.csv` for both paths.
   The 336 source lines are complete at rung 2. All six cases in the
   512-line test file now replay, including the host predicates and
   the rejected partial node. In `oracle/check.py` use
   `folder = ROOT / group` without the special case for lead.
   See `e701357a70` for that line and `066a6932a1` for deletion of
   the redundant ledger and the extra-ledger check in
   `oracle/combined.py`. Do not bring back the intermediate aggregate
   ledger. These changes leave one row per Rust path across the crate.
2. Keep the parent `oracle/check.py` run for the joined library and
   add a separate scratch copy of `lead/check.sh` like the other
   standalone groups. `e701357a70` separates the jobs in
   `oracle/combined.py` and collects the field cases, native counts,
   replays, faults and bypasses from the group receipt. Navigation
   must test the joined Wasm artifact. The existing lead job runs
   only the parent checks and misses the standalone probes.
3. In `oracle/integration.py` read `lead/oracle/adapter/fields.rs`,
   pass `AH_OVERFLOW_CHECKS=true` to the build and set Cargo's
   `profile.test.package.exact-android.overflow-checks=true` in the
   same command. See the eight-line change in `e701357a70`. The old
   parent adapter can then retire. The group adapter handles UTF-16
   pairs across loans, large strings and counter overflow. The release
   order including `storage/windows.lsrk` is already in `lead/join.txt`.
   No edit to the frozen declarations is needed.
4. After verification, update the field state in `GROUPS.tsv` and
   the field instructions in `PLAN.md`, `README.md` and
   `LEAD-NOTES.md`. The field group has its own check and evidence.
   See `4547a9cada` for the state change and `02bca06bfa` for the
   segmented adapter and six-case description. Keep the missing
   dependent visible. No real Cargo consumer exists at the Rust pin.

## Other changes available to the lead

| Reference and paths | Reason to apply separately |
|---|---|
| `759d044bb1`, `shared/oracle/imports.py`, `shared/check.sh`, import test in `shared/oracle/check.py` | Exercise all 39 state headers with independent producer and reader imports on native and Wasm. This detects layout mistakes hidden by concatenation. |
| `901ed8d479`, `shared/oracle/inventory.py` and its call in `shared/oracle/check.py` | Check the seam inventory against physical line counts, assigned readers, link targets and provider names at the pin. |
| `6efe9a80af` and `43ebf17709`, `shared/delivery_api.lsrk`, `shared/oracle/delivery*`, `shared/oracle/mutant.sh`, delivery check, `SEAMS.tsv`, `EXPORTS.md` and `shared/README.md` | K directs clipboard ticket delivery, cancellation on string failure and dynamic palette callbacks. The original JNI entries agreed on a million mock-host inputs. Retain the delivery entry in the shared report when combining with the lead's current module collection. This does not establish live VM coverage. |
| `55b9155290`, `oracle/bridge.py`, `shared/oracle/diagnostic.py` | Compare installed Rust calls to the generated ABI and reject a missing bypass control. Include the two diagnostic operations in flight using the existing refused-URL test. |
| `55b9155290`, `oracle/group.py`, `oracle/review.py` | Verify the actual compiler pin, JSON entry status, test names and three arms. Bound new mechanical samples to 40 edits and two jobs. The optional receipt check binds input and output hashes. Generate new receipts against the current graph before using it. |
| `55b9155290`, `oracle/source_cases.{py,lsrk}`, `effects/oracle/contracts.{py,lsrk}`, contract hook in `oracle/group.py` | Run HTTP registration, redaction and deadline source assertions on the same files as Rust. See the two test rows in `git diff 9103dc16d5 f97f1b64db -- effects/coverage.csv`. Revalidate on the effects writer's latest runtime before raising either row. |
| `55b9155290`, `effects/oracle/extra.rs`, and `452a7a2989`, `effects/oracle/setup.py` | Preserve the stale-then-due wake without a second query and the abort-before-dispatch case when adapting the probes to the incoming effects suite. A repeated query masked a lost arm. Include short loans, busy wakes, exhausted serials and empty transport tables from the replay additions in those commits. |
| `55b9155290`, `oracle/combined.py` and `oracle/independent.py` | Optionally reuse joined and shared results on identical inputs, including the joined Wasm file. Include flight and session in the effects key now that the effects writer joins them. Keep the default cold check and validate ledgers on every invocation. |
| `452a7a2989`, `SEAMS.tsv` | Check the ten effects adoption flags against the writer's updated manifest. The deadline, clock, packet, abort, exchange and five local-call stores now have consumers. |
| `d1c6230e92` and `80b5dd2c45`, `dialogs/coverage.csv` and corresponding discussion in `research.md` | Review whether the remaining Rust scene projection and engine calls are pure loans. The conservative row names those boundaries as partial until ownership is established. |

The old joined counts and older effects mutation keys do not describe
the incoming release. Regenerate the parent evidence after integration.
