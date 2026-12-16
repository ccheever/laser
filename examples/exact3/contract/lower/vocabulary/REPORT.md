# Contract lower vocabulary

Branch lane/contract-lower-g-vocabulary. The reference is Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The K compiler is
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. Rust 1.100.1 ran on macOS arm64.

## Coverage

All six assigned paths have rung 3 evidence for the K behavior in
coverage.csv. That accounts for 2,155 Rust lines on the assignment ledger.
No paths remain at rung 0, 1 or 2. None are at rung 4. The complete row
is part_colors.rs, 80 lines. Five partial rows account for 2,075 lines
of source containing both K-owned behavior and remaining services.
Those 2,075 lines are not a claim of full replacement. The lead owns
the wider crate ledger and all test-file rows belong to other groups.

## Verification

* Native release Lean approved 2,780 of 4,437 sites. The other 1,657
  retain runtime checks. The release Wasm suite approved 4,902 of 6,590.
* All 1,935 pinned Rust answers passed 113 native groups across optimized
  code, ASan/UBSan and Pilot. All 108 exported Wasm groups passed in Node.
  Five additional native tests come from vendored code.
* All seven build declarations matched, including ordered candidate
  counts of 96, 380, 170 and 30. The final application comparison matched
  102 lines byte for byte. It includes 13 paint rows and both accepted
  and refused thumb shadows and transitions.
* Eight simultaneous deliberate changes failed 15 groups, with a witness
  for each edit. The separate seed 1 kmutate sample rejected seven of
  eight. The remaining private capacity guard cannot fire with the pinned
  8,821-byte payload and 24,576-byte buffer. See mutation-survivors.tsv.
  tables.lsrk offered no candidates. This was a sample.
* The corrected adapter passed 205 contract-lower tests with three
  stock ignores and 25 exact-core-eval tests with no ignores. No failures.
  Both Cargo runs used --offline --locked --no-fail-fast. The evidence
  combines the final per-package runs in separate scratch target caches.
  The check phases ran separately. The default check.sh reproduces them.
* The seven paired word sweeps accepted 200,000 of 570,000 each time.
  Rust median 121,602,833 ns, K median 58,335,083 ns, combined peak RSS
  1,949,696 bytes. Machine load varied. No performance conclusion.

## Failures and limitations

The first integrated run exited 101 for contract-lower with
"error[E0463]: can't find crate for cl_ffi". The scratch build now makes
the binding library visible directly. The earlier green suite also
missed an empty Rust paint constant. The corrected adapter and extended
corpus were rerun. Cargo warned "unused dependency serde_json" at
contract/lower/Cargo.toml line 46 because the K build bridge reads the
kernel image. The reference manifest stays unchanged. See research.md
for earlier build, mutation and parity failures and fixes.

The repository gate timed out on three attempts. The first npm run check
reported ETIMEDOUT for caps tests, issues and reference validation and
"4 check(s) failed in 61.06s." On retry the seven budget categories,
22/22 caps tests and issue check passed. The second attempt ended with

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

A final offline retry repeated the same timeout and reported
"2 check(s) failed in 60.03s." Running python3 ref-check separately passed with 328 LLP documents,
2,239 references, zero errors and zero unchecked references.

## Remaining integration

* build.rs reads the pinned K schema image. A changed schema requires
  the kernel producer. Rust still renders Cargo output and file errors.
  There is no claim for arbitrary replacement schemas or panic text.
* dataset.rs needs the expression and plan owners for assembly, interning,
  row and origin publication, plus typed numeric spellings and kernel
  color replies. K owns the walk, ordering, refusals, motion and shadow
  requests. Rust still carries the original handles.
* editor_grammar.rs needs entry's typed parse, analysis and lowering job.
  K writes both grammars and chooses stages. Rust holds the results,
  displays provider errors and converts the JSON bytes to Value.
* style_hosts.rs needs class-expanded preorder, span identities and
  shipped target descriptions from the shared input producers. K
  determines scope, groups declarations and writes the warnings.
* vocab.rs retains a Rust cache of typed descriptors and borrowed return
  slices. Native and lint supply module admission and hints. K selects,
  orders and formats the results.
* part_colors.rs only forwards the ordered TextColor requests to the
  existing values service after K selects the spans and any local error.

No open compiler blocker. The lane BLOCKERS.md records the Lean loop
workarounds. The next integration step belongs to the lead and provider
owners. See NOTES.md for the adapter provider join and lifetime rules.
