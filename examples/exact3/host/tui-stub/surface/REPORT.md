# exact-tui-stub surface group

Both assigned files are partial at rung 2, covering 1,042 Rust lines.
No row is complete. Zero rows have highest rung 0, 1, 3 or 4.
No Rust test files were assigned. See AUDIT-RESPONSE.md for F1–F4.

## Ownership

* surface_js.rs uses eight shared types. K owns context, listener
  pages, unsubscribe index selection, dispatch and callback roots,
  wake and property requests, captured log entries and frame snapshots.
  Rust groups pages and performs Ibex heap inspection and binding.
  SurfaceStore retains the final Arc. The host calls the external wake
  closure and locks the shared sink.
* wire.rs uses five shared types. K owns signature lookup, field
  decoding, the traversal stack, reply encoding and diagnostic
  fragments. Rust lends Plan tables, keeps wide offsets and sibling
  links, assembles wide results and performs the Ibex operations.

## Verification

The full check ran from a clean Linux clone on compiler
`3214567e49a7c269f30b969994aa3e2fde1541a2` with rustc 1.100.1 (20ddd0171 2026-11-25).
It verified 26 provider files and tested arm64 Mach-O archives
with LLVM cross tools. Native macOS execution remains unverified.

* Lean approved 1,003 of 1,441 sites in the scalar archive,
  90 of 125 in the registry, 97 of 170 in the wire owner and
  823 of 1,142 in the formatter. Archives are counted separately.
* All 49 cases passed per arm on O3, ASan/UBSan, Pilot and Wasm.
  Rust matched 251 committed vector assertions and 15,000,000
  generated comparisons. All 51 targeted K faults were refused.
* Stock and adapted Cargo runs passed the same 15 tests. The
  default suite reached 34 bindings. The harness reached all
  43 and rejected 43 omissions and 43 discarded returns.
  Public controls rejected 10 stock substitutions after K calls
  and 10 entries with poisoned returns.
* Three changed modules refused 120 of 120 fast sweep faults.
  Across nine modules the recorded samples refused 354 of 360.
  Six registry edits have documented equivalence arguments.
  All nine input and runner digests matched.
* The parent replay passed 85 tests per native arm. The K-only
  check passed without a Rust tree. The repository check passed
  22 caps regressions, issue formatting and LLP validation.
* Nine rotating triplets of 200,000 signature queries gave medians
  of 29.66 ms for Rust and 195.02 ms through K. The median paired
  ratio was 7.10. Median peak RSS was 36,175,872 bytes for both.

## Open limits

Cargo metadata lists no reverse dependency. Rung 3 requires one.
The next step needs live Ibex handles and reentrant callbacks,
a last-reader protocol for terminal frames and shared wake and log
operations. Wide page indexing and assembly still use Rust. The
4 GiB mapping exercises input lengths and ignored tails. The lane
did not allocate a 4 GiB result or a fully populated tree that large.
See BLOCKERS.md and NOTES.md for the requested host operations.
