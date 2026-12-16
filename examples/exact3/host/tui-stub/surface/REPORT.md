# exact-tui-stub surface group

The two assigned files account for 1,042 Rust lines. Both are partial
at rung 2. There are zero complete rows and zero rows whose highest
rung is 0, 1, 3 or 4. No Rust test files were assigned here.

## Ownership

* surface_js.rs uses eight shared types. K owns the context and
  listener tables, text, dispatch and callback roots, wake and
  property requests, captured log entries and frame snapshots.
  Ibex executes JavaScript and renders stacks. SurfaceStore retains
  the final Arc. The host calls the external wake closure, locks the
  shared log and handles some native methods and allocation errors.
* wire.rs uses five shared types. K owns signature rows and lookup,
  decoded nodes, the typed traversal stack and root indices, property
  requests, canonical replies and diagnostics. Rust lends Plan
  columns and calls Ibex for heap access, coercion, VM value
  formatting and actual root operations.

## Verification

* The independent check verified 26 provider files. Lean approved
  966 of 1,397 sites in the scalar archive, 90 of 125 in the
  registry, 97 of 170 in the wire owner and 816 of 1,135 in
  the Plan formatter. Each archive is counted separately.
* All 45 cases passed per arm on O3, ASan/UBSan, Pilot and Wasm.
  Rust matched 251 vector assertions and 14,000,000 generated
  comparisons. All 47 targeted K faults were refused.
* Stock and adapted Cargo runs passed the same 15 tests. The default
  suite reached 38 bindings. The harness reached all 40 and rejected
  all 40 omissions and 40 discarded returns. It rejected all
  10 public Rust substitutions and 10 entry-specific poisoned returns.
  One earlier run lacked a substitution marker. Replaying all
  bindings and repeating the full check succeeded. The cause of
  that missing marker is unresolved.
* The recorded samples rejected 350 of 360 edits including 9 bounded
  challenges. See mutation-survivors.tsv for 10 equivalent changes.
  The original hashes and compiler pin remain for unchanged files.
* The parent replay passed 82 cases per arm. npm run check passed
  all 22 caps regressions, issue formatting and LLP validation.
* Nine rotating benchmark triplets gave median times of 31.79 ms for
  Rust and 402.48 ms through K per 200,000 signature queries. Median
  paired ratio was 11.44. Both had median peak RSS of 36,175,872 bytes.

## Limits

There is no reverse Cargo dependency, so rung 3 is unavailable.
Both files still need a live Ibex provider and reentrant rooted
handles. The terminal needs a last-reader release protocol. The
worker needs shared wake and log completions. Large loans still
require segmentation above the generated owner limit of i32::MAX.
See NOTES.md for the requested operations and BLOCKERS.md for the
minimal examples. No shipping replacement is recommended.
