# Store and column ownership

[observed] The initial route replay compared eight inputs with unmodified Store::get and Store::has in the fallback fixture, including losing and shadowing a source and the actual number of holds. All four local families passed on the three arms with 82 approved and 26 residual sites. The inherited binding and poison cases only cover a subset of their fixtures. The allocator and revision operations already have an integrated adapter in the shared driver.

[inferred] LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification support keeping widths fixed and a single publisher. The route result carries both backing choice and required holds. The compiler specializes private named callbacks but leaves Rust lifetime and unwind boundaries intact. No dependency copy is needed beyond the lead's game/data and base snapshots.

## Page publication

[observed] The next slice added 320 edits with seed 0x715389cd over two shared pages of 64 or 512 rows, plus 30 dense runs comparing the revision, work charges and every word reported by Column::marked_words. The counters come from Rust after each edit. Overlap, gaps, full pages and injected last-row and per-row faults are included. The ordinary write check compares each new mark and the exact expected bit in a reset word. It does not compare private window history with Rust. Boundary checks cover turnover, a partially completed overflow and deferred release separately. Lean accepted 223 sites and left 97 checked for the local suite.

[observed] The first expanded verification reported `slice.function 38 failed Lean cutpoint check` and `slice.function 43 failed Lean cutpoint check`. Moving a single page comparison into gs_check_dense_marks resolved both without changing the inputs. The adapter lends initialized Cell arrays synchronously and retains typed addresses. This is distinct from giving K ownership of a row containing arbitrary Rust values.

## Prepared page baseline

[observed] The [eleven pairs](bench.json) update one million row marks selected by a fixed LCG in a single 512-row page. Both optimized paths update 512 stamps and eight recent words on the stack, then compare a checksum over all words and the final revision. The Rust loop is the inlined prepared portion of Column::mark, with Cell access. K crosses a generated call boundary for each write. No heap growth or page acquisition is timed. Median paired elapsed change was +777.4%, and the Rust repeat was −0.21%. Both processes peaked at 2,015,232 bytes RSS. Interruptions were large, including a 42 ms repeat versus 1.18 ms on the first Rust run. These measurements include shared-machine noise. They establish neither a stable slowdown ratio nor integrated performance.

## Initialized byte columns

[observed] The independent GsByteColumn session owns an arena of page bytes and a directory of descriptors. A current page shares the retained descriptor until its first edit. Restore can turn a live page into a hole and recycle the old backing. Reuse clears the entire presence header. The session permits one retained table at a time and releases all arena storage on destroy. It can be tested without Rust source from the committed byte vectors. The input generator uses the fallback fixture's own component types and unmodified store, including the 135-row captured source, mixed pages, the last sparse override, removals and seeded changes after release.

[observed] The owner build succeeded but my first check looked for the portable build's `ok` key and raised `KeyError: 'ok'`. The session check now requires a successful process, Lean mode, a real binding run and the reported proof counts. The first 1,279 operations matched in the session. The portable replay includes an explicit tiny arena rollback and a denied detachment with a retained snapshot. See [byte evidence](byte-evidence.json). These results concern byte-safe payloads and projected numeric values. No pointer-bearing Rust values are read as bytes.

## Lending under Miri

[observed] The only conditional test in these five files deliberately aliases a live writer. A direct foreign call failed with `fatal error: strict provenance is not compatible with calling native functions`. The adapted Miri process now sends scalar arguments over scratch files and waits for the compiled K result. It enables filesystem I/O while retaining strict provenance. All accesses to the writer and reader remain interpreted. The current-row control returned 461 and passed. The injected case returned 1 and produced the expected undefined-behavior diagnostic in sound.rs in both stock and adapted builds. See [Miri traces](miri.json). This separate graph exercises generation, preparation, revision and lending. It does not check the native slice boundary inside Miri.

## Native case replay

[observed] The pinned and adapted suites each passed 370 tests in store and 887 in core. The five original integration files were byte-identical in both trees. We ran the same 73 native cases individually against each build, including the ignored measurement case. The [case ledger](cases.json) records every group entry reached and the first line of every panic message in order. All 415 lines matched. Every case reached at least one group entry and every one of the twenty portable exports was reached somewhere. The joined negative controls separately refused a missing result from every linked group entry. The Miri-only witness is accounted for separately.

[inferred] This shows runtime adoption of the named operations. The case ledger relies on the original Rust assertions for outcomes, including payloads and unwinds. It is stronger than a successful link, but a hit in fixture construction alone cannot attribute a whole assertion to K. Only the selected vector families are portable across all K arms. An adapter with a native typed table, registration metadata, guard destructors, panic sites and Rust bundles is still necessary.

## Adapter outputs and contract boundaries

[observed] After the whole-suite bypass tests I separately replaced each of twenty successful results, including mutations of writable buffers. The first run reported `SURVIVED column_turn 0` and `9 controls, 19 wrong answers refused`. Merely reading revision did not close the prepared page. Using the actual presentation close between edits forces rotation and exposes the missing previous bits. Nine clean controls passed and all twenty altered runs failed in [answers.json](answers.json). The additional Rust effects checks cover a neighboring presence bit, private page reuse after a capture and the two recent windows.

[observed] The release harness borrowed the pinned profile including checked arithmetic and one codegen unit. The five files each ran on stock and the adapter with 50 passing cases total on each side. The single ignored case is the sparse timer. The release-only path verifies that the work counters disappear. See [release.json](release.json).

## Integrated timing

[observed] Eleven paired runs of the original ignored release workload gave median elapsed changes of +90.54% at 1,024 entities and +254.29% at 8,192. The middle half of paired changes ran from −26.61% to +186.39% at the first size, and +160.75% to +288.06% at the second. The Rust repeats were −5.07% and +17.14% at the median. Median peak resident bytes were 3,424,256 for stock and 3,506,176 for the adapter. The [initial individual measurements](sparse-before-seams.json) include scheduling outliers. For comparison, the middle half of differences for the prepared-page loop ranged from +46.47% to +1,089.23%.

[inferred] Native calls per write, metadata checks and the hold and query providers are included in different proportions. These measurements cannot assign the difference to one of them. Neither workload supports a parity claim.

## Repeatability

[observed] Rerunning the original Miri bridge on a warm target reported `unsupported operation: open not available when isolation is enabled` in the stock control. Restoring the unmodified files also restored their original timestamps and Cargo reused the newer adapted objects. Separate stock and adapted targets now preserve isolation on the stock side. The control also requires zero exchange requests.

[observed] The initial kmutate sample had six surviving edits in 236. The valid-input suite could not distinguish weaker preconditions for a full allocator, an index equal to length and a row equal to stamp count. The added [contract probe](oracle/contracts.rs) exercises all three through generated bindings and requires ContractViolation with unchanged state. A fourth edit removes the retired-count requirement. The control passes and all four edits fail that probe. The [three equivalent edits](mutation-survivors.tsv) assign a value to itself, return an identical minimum or remove a duplicate read-only presence check. The initial aggregate audit returned a nonzero result for the then unclassified access and column survivors. The group runner checks the specific operator and line, runs the contract probes and requires an explanation for every remaining survivor. I interrupted the first run of this runner to fix matching an operator against an entire precondition, then restarted from scratch.

## Retained schema

[observed] On the integration merge, a direct owner import through symlinks failed with `expected a unique sibling file for listed.lsrk`. With a real sibling, the compiler reported `owner dependencies must contain only public records and imports`. The schema client keeps named imports, links the lead's listed functions in the scratch owner unit and imports the published fields module through a hard link. It never maintains another definition in this directory. The first mutation run exposed nine unobserved changes, including a missing registry path and an exact-capacity refusal. The result now distinguishes a bound slot from a numeric base, and the session test covers empty lists, duplicate lists and IDs, refused pending declarations, owner isolation and the largest representable count. The revised sample rejected 40 of 40. In the scratch adapter all three session operations rejected both skipped calls and replaced answers.

[observed] The registry is private to one session with one schema. Each column position supplies a nonzero local identity. The session owns all declarations and the base array. A capture stores a shared session handle. Query results remain subject to the Rust TypeId check. Unique registration scans the previous members and can be quadratic for a large schema. A list alias cannot alter the first registered base. The remaining typed bundle, reference, capture and callback dependencies are described in NOTES.md.

## Column records

[observed] The new state.lsrk is joined with published fields and the loan module. The adapter retains the generated records in cells, with all scalar writes routed through K. A page copy checks the shared copy budget, a close advances the watermark, and the hook latch is split into the changing and refused fields. A false response leaves the live record unpublished. Each page has its own GsSide. A new floor also makes that page current, a new hash becomes valid, and a copy invalidates the previous subpage count. Dense presence checks include empty, missing, cross-word and clipped suffixes. The last usable entity index is tested with a one-row loan. The local Lean result rose from 223 to 267 approved sites, with 120 residual sites in the larger graph.

[observed] During bring-up, the missing-control assertion identified all four newly exported operations before I added their negative controls. The separate release preview reported `package collision in the lockfile` when the same game/data crate was referenced by a symlink and by its real path. Both manifests use the same path on the repeat. No source fixture changed.

[observed] In the 40 state mutations two condition deletions survived. After validating a one-row request, gs_loan_write must request the private page, and untracked gs_loan_publish cannot refuse. The ready flag is local to the call. The returned row and the subsequent stamp are unchanged by either deletion. See mutation-survivors.tsv. This validates offset selection for the prepared page. It gives no evidence for a persistent typed loan across calls. The initialized-byte owner requests the page before detachment and publishes only on success.

[observed] The combined graph after the integration merge had 484 native and Wasm approvals each, versus 487 in the previous branch graph and 460 in the new lead graph before adding this group. The local graph grew by 44 approvals. The lead changed the shared registration, lookup, statistics and lifecycle paths between the two graphs.

## Audit inputs

[observed] The schema session and the state unit were the only production K files edited in this pass. The original 236 samples remain historical. The [new sample](seam-mutations.json) records per-file source, vector, script, vendor and compiler identities. The 80 samples ran before the new fast-stage guidance. Future changes use kmutate's fast stage, isolating the edit vectors for the state unit and checking the owner graph before linking its native session. The first fast run resolved the local adapter.py instead of the root adapter package and raised `ModuleNotFoundError: No module named 'adapter.integrate'`. Replacing the import root after loading the schema helper resolved it. Both new fast checks passed unchanged. The independently registered regression mutations still run in the lead's shared check.

[observed] The optimized Cargo check issued two `unused_parens` warnings for the comparisons of GsShared.frozen in the generated store adapter. The checked code retains these parentheses. The lead's shared layout and provider sources remain unchanged.

## Rerun after adopting the shared records

[observed] The [new release samples](sparse.json) had median paired changes of +109.76% and +110.53% at 1,024 and 8,192 entities. The interquartile ranges were +107.54% to +119.74% and +92.68% to +124.32%. Median repeat Rust changes were +9.76% and −2.63%. Median process peak resident bytes were 3,391,488 for Rust and 3,440,640 for the mixed store. The paired comparisons show substantial overhead on both sizes. The host load and shared providers changed since the initial run, so the change in ratios cannot be attributed to the registry alone.

[observed] After the merge, 73 original case pairs reached all 24 group portable entries and three schema methods, with 415 matching panic first lines. All 27 skipped calls and all 27 substituted results failed their controls. Both suites still passed 370 store and 887 dependent tests. The supplementary release check passed 50 assigned cases on each side. The direct Miri bridge and byte owner are separate checks. No source row has all of its required ownership and callback operations.
