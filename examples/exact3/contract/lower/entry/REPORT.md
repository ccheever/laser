# Contract lowering entry report

Branch lane/contract-lower-g-entry. Integration base 31a620780c,
Exact3 fa6a2bcc, Laser 3214567e and rustc 1.100.1.
This is a blocked partial port. No source file is fully replaced.

| Rung | Files | Assigned Rust lines | Scope |
|---|---:|---:|---|
| 3 | 6 | 2,278 | Three partial sources (2,043) and three replayed support tests (235) |
| 2 | 0 | 0 | |
| 1 | 0 | 0 | |
| 0 | 5 | 1,579 | Cross-cutting tests awaiting the complete lowering pipeline |
| Total | 11 | 3,857 | Physical lines per the brief |

The aggregate counts an additional trailing segment per file, yielding
3,868 lines. Line counts measure assigned files, including unported
portions. The nine K production files total 512 lines.

## Ownership changes

No row changed rung or reached complete. The three source files each
gained K-owned work in the integrated overlay.

* **lib.rs** now uses sorted K arenas for fixed constants, declared
  type IDs, static-data derive IDs and combined canvas targets. Numeric
  style misses use base_float. Rust emits Plan constants and still
  supplies per-component target names, declarations and typed scopes.
* **entry.rs** passes asset, body and unnamed diagnostics separately.
  K stores the retained ClDiagnostic rows, compares the original pools
  and returns the first 20 distinct occurrences in order. Rust retains
  the original spans and performs theme display rewriting.
* **cx.rs** stores pending raw icon path bytes and synthetic candidates
  with strict flags in K owners. The adapter converts Unix OsStr and
  OsString values and publishes owned Rust results at drain time.

## Checks

The unchanged baseline and the new check both ran on Laser 3214567e.
Run `./check.sh` in the entry group with the lane environment.

| K module | Lean certified | Runtime checks | Tests per arm |
|---|---:|---:|---:|
| Entry and shared dependencies | 235 | 99 | 94 |
| Memo owner | 98 | 99 | 2 |
| Diagnostic groups | 37 | 25 | 2 |
| Capture owner | 12 | 8 | 1 |

The modules share helpers, so counts are per build. All 99 tests ran
on optimized native, sanitizer, Pilot and Wasm targets. Another 31
batches compared 1,963 support expressions on the same targets.
All 19 vendored base files matched the newest snapshot, 007.

* The seeded comparisons exercised one million fixed inputs with
  float results compared by bits, one million type updates, one
  million child context pairs and one million diagnostic cases in
  each layout. There were 969,000 diagnostic refusals. The capture
  run covered one million Unix paths and one million candidate
  messages, including 247,782 malformed UTF-8 inputs. See
  [research.md](research.md) for what each Rust reference covers.
* Both stock and adapted suites passed 205 contract-lower tests
  with three ignored and 177 exact-engine-origin tests with two
  ignored. The check compared individual names and statuses.
  The crate suite made 37,119 calls to the memo owner, 824 to
  capture and 791 to the three-group selector. The fixture check
  matched 626 inputs and 485 results in 34 cases byte for byte.
* All 17 adapter entries had skip, bad-result and equivalent-result
  controls. The 34 bad or skipped calls failed the probe. For 17
  substitutes, the answers still passed the probe and the completion
  trace rejected the bypass. The replay uses recorded successful K
  scalars with the same mutable outputs. It does not independently
  reconstruct each private ABI scalar in Rust. The stock comparisons
  check the externally visible results.
* The baseline mutation digest matched. The six unchanged files
  retained 206 refusals out of 211. The changed files rejected
  118 of 120, including 117 in the fast stage. All seven equivalent
  changes are in [mutation-survivors.tsv](mutation-survivors.tsv).
  The check also rejected 15 explicit K faults.
* The ledger audit read 186 paths. The repository check passed all
  22 budget tests, issue formatting and LLP reference validation. See [evidence.json](evidence.json)
  for pins, hashes, individual call counts and commands.
* `./check.sh bench` measured 1,048,576 package line lookups per
  sample. Nine pairs produced median times of 1,772,851 ns for Rust
  and 2,054,224 ns for K including the ABI. Combined peak RSS was
  81,120 KiB. This small lookup was slower in K.

## Remaining work

* cx.rs needs typed K storage for declared views,
  reusable design scans, retained rows and leftovers during real jobs.
* entry.rs needs checked selective and inline expansion, component
  admission, carry, warning and asset producers, account finalization
  and CollectionPlan validation and encoding. In the overlay the two
  const tier methods are runtime calls. Const use is unverified.
* lib.rs needs the absent elements dispatcher, scoped inference,
  declaration and expression writers for the live builder, and the
  Forma walk from materialized designs to checked package references.
* attr_cuts and its legacy and press modules need the full attribute
  and mapped element walk. Press also exercises a parser refusal.
  The 1245 regressions need live state, reveal and design checks.
  The 1254 data and SVG cases need checked data and SVG arm hoisting.
  These test cases run in mixed integration. All five files stay
  open until every input can run through the K pipeline.
* The earlier 642-file parent assembly failed with eight unknown-function
  diagnostics. The collections helper alone then exposed two shadowed
  scale imports. The qualified scratch join passed with zero diagnostics.
  The updated 645-file scratch join passed Lean verification with
  36,748 of 58,450 sites certified. See oracle/join_probe.json for the source hashes.
  The lead must apply the assembly change in NOTES.md. Shared sources
  were left unchanged.

The generated owner binding rejects individual slices above i32::MAX.
The diagnostic projection uses u32 offsets within each pool. Wide
fields remain unverified. [BLOCKERS.md](BLOCKERS.md) has the eight
file-level dependencies, their line counts and nine K repros.

The exact aggregate failures are in oracle/combined-failure.log and
oracle/collections-failure.log. The first adapter run with mutation
validation stopped on FileNotFoundError for mutation-survivors.tsv.
The reviewed file now passes. The first large Wasm test build hit
a 65,536-byte stack limit. Its 512 KiB test stack permits the full
input. See research.md for earlier build and probe diagnostics and
evidence.json for the successful commands, counts and pins.
