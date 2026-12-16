# Lengths group results

The group covers six files in exact-kernel-style at Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The check used Laser
3214567e49a7c269f30b969994aa3e2fde1541a2 and the shared style
providers through integration 6af607bf61. The ledger counts the
highest passing rung once per file. Rung 3 on partial rows covers
the K paths listed in coverage.csv.

| Rust source under kernel/style/src/style | Lines | Status | Rung | Remaining owner or limit |
|---|---:|---|---:|---|
| relative.rs | 994 | partial | 3 | Rust holds the tuple vector, comparison references and live property blocks. Env and the row codec are borrowed. A snapshot needs persistent comparison slots. |
| scale.rs | 795 | partial | 3 | Arbitrary static schema borrows and callback invocation remain in Rust. The shared evaluator rejects bare 4px, so K uses the shared dimension parser after substitution. |
| theme.rs | 494 | partial | 3 | Rust retains the Arc, thread-local guard and recursive predicate driver. The public parser can return any type and observe callback order. |
| metrics.rs | 475 | partial | 3 | Process atomic, role session, borrowed static fields and indexed panic remain in Rust. |
| theme/typeface.rs | 261 | partial | 3 | The stack closure can distinguish raw spellings. Borrowed results use spans whose absent end aliases u32::MAX. |
| relative/wire.rs | 205 | complete | 3 | K owns prefix encoding, order, errors, cursor and pending publication. The shared K calculation codec validates the font tree. Reader, Writer and live style storage are borrowed. |

Totals at rung 3 are one complete file (205 lines) and five partial
files (3,019 lines). No files remain at rungs 1 or 2 alone. Only the coordinator
can assign rung 4. The five partial paths still require segmented text for inputs
above the binding's u32 length. The wire path borrows at most ten
prefix bytes at a time and uses the calculation provider's bounded
node window. See “For the lead” in lengths/NOTES.md for each missing interface.

## Checks

- The lengths check rebuilt the stock Rust vectors and reproduced
  6,092 records in the integrated executable. All 279 replay tests
  and five additional boundary tests passed on native O3, forced
  ASan and UBSan, Pilot and Node Wasm.
- Lean recorded 2,004 approved and 1,324 residual sites on each
  target. The K-only build reproduced the same source, native archive
  and Wasm module with the Rust tree variables unset.
- Seed 789153 exercised 21 generated streams with one million
  iterations each and six further comparisons in each iteration.
  Seed 390317 compared one million additional public wire patches,
  including 360,166 rejections after a committed row. The harness
  compares cursor, error and re-encoded state even on failure.
- Unmodified style and exact-svg-file suites passed 153 and 30 tests
  respectively in both workspaces. Binding traces showed calls into
  K from both suites. Skipping each of 61 bindings individually
  changed the answer or failed the example.
- All 166 targeted mutations were refused. Of 72 sampled faults,
  68 failed the existing checks. New boundary tests refused the
  remaining four. There were zero timeouts. Six additional negative
  variants check these sites, both comparisons on a shared line and
  an exact-capacity scale output.
- The repository check passed, including 22 cap tests, issue checks
  and 2,549 references. There were no unchecked references.

## Timing

Nine paired release samples of 140,000 typeface projections gave a
median paired increase of 150.13%. Separate medians were 64.778 ms
stock and 178.990 ms integrated. Median peak RSS increased from
1.50 to 2.25 MiB. The stock control median of 51.731 ms illustrates
the variation on this shared host. See baseline.json for raw samples.

## Crate-wide blocker and earlier failures

The aggregate command `./check.sh joined build` stopped before the
combined suites. The storage ledger has only a header. Its manifest
assigns twelve paths.

    File "oracle/groups.py", line 25, in groups
        assert sorted(assigned)==sorted(r["rust_path"] for r in csv.DictReader(table)), name
    AssertionError: storage

The focused check built the published API from the manifests,
verified imports and checked the flat production source. It leaves
the lead's ledger audit in place. No crate-wide completion is claimed.
An earlier aggregate attempt reported
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
The original projection comparison failed on two NaNs, a mutation
run reported `AssertionError: ['references', 'terminalUnit']`, and
the sweep verifier rejected the old scale hash after simplification.
The corrected runs and earlier diagnostics are in research.md.

## Reproduction

After sourcing the lane environment, run the following commands in
examples/exact3/kernel/style/lengths.

```sh
./check.sh
./check.sh build
./check.sh bench
```

The full check writes evidence.json. The benchmark writes baseline.json.
The separate aggregate retry uses `./check.sh joined build`.
