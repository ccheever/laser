# JavaScript API audit response

## Darwin follow-up at 03cc742837

**G2 and R9.** We enumerate the public adapter bodies including Default and Display. Across six traces every one of the 13 entries has its own early return, its own changed K answer and a separate run that masks the changed answer by returning the stock Rust result. The driver requires the binding call to remain visible in both changed runs. For stateful operations the injection uses the corresponding stock effect on the trace, including the original factory configuration and successful record publication. The 24 result edits per trace include malformed tape, action and record metadata. These checks cover the sampled paths, including a refused list. An input-specific bypass elsewhere can still escape.

**G3 and R12.** Long diagnostics now get their punctuation and field positions from ja_render, with each field validated through K in pieces of at most 65,536 bytes. The entry program splits a four-byte character at the nominal cut and puts both placeholder bytes in the original text. It compares length and digest of Display and CallFailure against the stock implementation. This relieves the output length limit on composed messages. Contiguous slices for decoding and the owner arena still have u32 limits. Infallible methods cannot convey a binding error. Host exhaustion was not exercised.

**Coverage.** The execution mode method still lacks const qualification. Both public tables are projected from K. The pinned Rust compiler rejects a direct const call to linked K with E0015 and const_eval_select with E0658. N1 concerned only the packer parser.

**Time and G5.** The audit stopped all three checks after 43 minutes. The runner now reads Lean totals from each target build, stages the writable Rust packages, shares Cargo dependencies between stages and caches only stock Rust outputs. A single mutation build per group keeps an independent changed call path and named witness for each edit. The driver checks every unmodified test and the exact set of failed witnesses. Full-asset changes run with distinct exports in fresh Wasm instances. All vendored base files matched 007 before testing. The full check verifies the bytes against the newest snapshot. See research.md for the rerun and timing limits.

## Round 3

**G2. Adapter controls.** Six independent examples vary the rule, numeric argument and retirement fault. Every trace now exercises both a successful list and a refused one. Each bypass must reduce the associated K call count and change the public trace. Each altered answer must change the trace after the binding ran. This includes the message for a refused list. An input-specific substitution outside the tested paths could still escape these controls.

**G3. Runtime errors.** The adapter now checks binding results, dispatcher requests, record indices and lengths, shape IDs, UTF-8 views, option children and collection counts. An invalid plan projection returns BadArguments. A failed operation during dispatcher construction or a call returns a runtime fault through the existing error channel. The instrumented check injects an invalid render length, unknown tape tag, impossible string span, missing child, excessive count, bad dispatcher action, bad record length and unknown fault. A panic or unchanged trace fails the check. Infallible methods have no error channel. They use conservative fallback values on binding failure, including Forbidden for a failed access lookup. These fallbacks are outside the Rust parity claim. Exhaustion and inputs beyond the u32 slice ABI remain unverified.

**n6. Table order.** The check swaps the last two JA_SCRUB bytes in the portable replay. The existing vectors verify the order. The runtime adapter and constant projection depend on K as before. Rust const evaluation still cannot enter the K binding, so execution_mode.rs remains partial.

The full check compares the base files with snapshot 007. The earlier sections below describe the preceding audit rounds.

## Round 2

**G2. Result checks.** The instrumented entry example now runs independently on three traces. They use different runtime fault variants, global names, modes and numeric payloads. Each trace starts in a fresh process, so a cached prefix from the previous call cannot hide a change. The driver checks the original trace, each early return and each altered K answer separately for each input. The evidence records the calls, changed-result digests and bypasses in entry_cases. The generator and session tests still use the uninstrumented bindings. These controls sample inputs and cannot exclude a substitution confined to an untested branch.

**G3. Decoder errors.** The decoder now propagates failure from ja_plan_columns as BadArguments, as it does for the node count. A mismatched count also returns BadArguments. The K tests cover exact and short columns. The million-case comparison checks successful decoded values and the full rejection diagnostic. The generated bridge represents one slice length with u32. A single input above that limit remains outside the bridge and may differ from Rust. This run did not allocate a 4 GiB argument.

**G5. Dependencies.** All base files match snapshot 006. The vendored engine API wire module was also refreshed. This module is outside the runtime join.

## Round 1

### F0. Detect ignored K answers

The reviewer’s seed A replaced the decoder. The old call-count check rejected it. Seed B retained calls and discarded the answers. That passed the old check.

The shared driver in `oracle/bypass.py` now performs two independent experiments on a scratch build of the integrated example. It first bypasses one adapter entry at a time. Then it executes the real K call and changes one returned value or output field before the adapter consumes it. The unmodified Rust trace must agree with the unmodified adapter. Each changed answer must change the public trace, with a successful process exit and the corresponding K symbol observed. A missing call, ignored answer, compilation failure or crash fails the check. The changes include retirement, fault kind, all three rendering operations, argument sizing, decoded payloads and the record read back from K. See `bypasses` and `changed_results` in the evidence.

I also reapplied the reviewer’s decoder substitution in a scratch integration. The bypass failed at decode_arg_list. Retaining the call while substituting the Rust retirement or fault-kind answer passed the early-return controls but failed the new check at retires_vm and to_call_failure respectively.

### F3. Constants, ownership and argument lengths

* The staged adapter removes the original Rust rule and scrub tables. `oracle/constants.rs` reads names and policy bytes from the built K library to supply only the public constants. The Rust vector generator independently checks every name, all policy columns and both actor contexts. The K-only build never reads Rust source.
* Runtime rule selection calls `ja_access`. The bridge still exposes `GlobalRule::access` as a runtime function. Stable Rust cannot call the K ABI in a const expression. The execution mode row remains partial for this signature gap.
* The caller supplies the generic factory and engine. The adapter runs their requested effects, holds typed shape handles and materializes console strings and the borrowed record slice. The K session stores the configuration, module, signature descriptors, byte log, counters and retirement state. The original seeded tests, Ibex and the two native session traces exercise effect order and publication. The changed-result checks perturb both a factory configuration word and a published record.
* Argument sizing now counts nodes in K. The shared decoder writes separate tag and payload slices, each one element per node. The adapter no longer multiplies the input length by two or limits that product to a signed 32-bit value. The million-case comparison checks the counter, both tape decoders and the split output against the Rust result. `oracle/plan_cases.lsrk` tests exact and short columns. The generated ABI still requires each individual slice length to fit u32.

### F4 and F7. Shared base and surviving faults

Refreshed number.lsrk from base 006. The check verifies all base copies against the published snapshot. The main K replay now tests operation 4 with ample output space (a8), a nested tag 8 with a full following count (p1) and a valid record instead of a list at the root (p4). All three changes are in `oracle/mutations.tsv`. The original operation-4 test was in the separate ABI suite. That suite also checks operation 5 now.

All commands are relative to the crate. Run `./check.sh build` without RUST_TREE, then `./check.sh` and `./check.sh bench` with the pinned tree. The README lists the per-file mutation commands. The Rust tests and shipping crate are unchanged.
