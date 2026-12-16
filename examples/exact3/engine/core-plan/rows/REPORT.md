# Core-plan rows on compiler 3214567e

## Coverage

All seven assigned files have rung 2 evidence. No file reached rung 3.
No test paths were assigned. Partial counts include the full length
of each affected source file.

| Rung | Complete files | Complete lines | Partial files | Partial lines |
|---|---:|---:|---:|---:|
| 2 | 3 | 296 | 4 | 2,401 |
| All other rungs | 0 | 0 | 0 | 0 |

The 2,697 lines include one promotion since the pre-change check.
**rows/runs.rs** accounts for 201 lines. CpRowsPatch now owns survivor
spans, insertion descriptors, UTF-8 bytes and all position lookups.
K compares recurring keys with the core-eval provider, selects identities,
plans edits and accounts for visits. Rust holds a session handle and
converts the existing kept and candidate loans to the requested types.
The previously complete index and readers rows cover 95 lines.

## Checks

The full pre-change run on Update 7 reproduced the census failure
in both builds. The updated check covers 47 weighted selections,
94 map operations and 159 trace records. It compares 4,096 generated
site batches and 4,096 run and installation transitions with original
Rust. A further million iterations exercise instruction scanning, page
projections, address encoding, owner parsing and binary64 identity
and key comparison. Raw-bit inputs include both zero signs, subnormals,
both infinities and two NaN payloads, including in nested keys.

- All 49 portable tests passed on optimized native, forced checks with
  sanitizers, Pilot and wasm32. Lean approved 1,296 of 2,106 suite
  sites and 533 of 1,122 library sites. The remaining 810 and 589
  sites retain runtime checks.
- Two tie changes and 19 named faults must fail at runtime. The
  adapter audits cover 62 generated calls, 15 direct map operations
  and 11 direct run methods.
- The selective kmutate sweep refused 298 of 301 changes. The other
  three are equivalent changes to a dead return and two preconditions
  already guaranteed by callers. See mutation-survivors.tsv and the
  pin and source digests in oracle/sweep.tsv.
- Seven alternating benchmark pairs agreed on checksums for 188,000
  selections per arm. Median times were 40.34 ms Rust and 47.60 ms K.
  Median peak RSS was 11,520 KiB Rust and 10,752 KiB K. These are
  run selection measurements on a shared host.
- The parent ledger accepted the seven claims. All 52 combined build
  and link steps passed across 12 groups. Lean approved 9,808 of
  17,083 joined sites. The repository checks passed 22 budget tests,
  issue validation and reference checks.

## Integration

The final stock and adapted runs matched on all 637 named outcomes.
The two census files are byte-identical. Each build passed 457 core-plan tests. The dependent
exact-engine-origin passed 177 tests including its doc test and
ignored two. Stock and adapted Cargo each returned 101. The default
check exits 1 and preserves the failure. The pinned
app_and_declared_fixture_plans assertion in tests/census.rs reports

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger

The shared census SHA-256 is
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The original reference, ledger and assertions are unchanged.

## Remaining ownership

| Partial file | Lines | Moved into K | Required provider operation |
|---|---:|---|---|
| rows.rs | 1,473 | Reads, slot generations, charges, dirty sets and visit order | Invoke the mounted renderer with the original scope and writable graph |
| rows/remade.rs | 471 | Site lookup, grouping, override and adjacent deduplication | Resume the enclosing frame around a nested turn |
| rows/install.rs | 329 | Entry map, transfer order, overrides and position updates | Publish or retire the staged Instances<Value> graph |
| append.rs | 128 | Plan page resolution, landing requests, suffix selection and charges | Borrow Book, key ledger and Forest::appended over the original Scope |

See BLOCKERS.md and repro/ for the reduced K programs and diagnostics.
The lead's shared mounted handles select the correct provider. They
still need the payload and callback lifetimes listed in NOTES.md.

## Handoff

The four remaining rows need the provider operations above. Rung 3
also requires the pinned fixture ledger to agree with the stock run.
The checked-in evidence retains the failing exits. The supplemental
combined build and mutation samples are in oracle/combined-evidence.json
and oracle/sweep.tsv.
