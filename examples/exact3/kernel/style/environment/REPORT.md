# Environment group handoff

The assigned 1,173 Rust lines reached group rung 3. No files are
at rungs 0, 1, 2 or 4. The crate-wide result belongs to the lead.

| Rust source | Lines | Status | Rung |
|---|---:|---|---:|
| kernel/style/src/style/cells.rs | 237 | complete | 3 |
| kernel/style/src/style/env.rs | 936 | partial | 3 |

No row was raised. All six published callbacks now run in K.
The remaining gap is constant construction in Rust. The
adapter converts public fields, lends Vec and String backing
and performs synchronization and host I/O.

| Shared module | Work now performed in K |
|---|---|
| projection | ks_style_props_row_projection reads the stored property during mask scans. |
| insets | ks_env_hooks installs the link, ks_env_region_substitution resolves region offsets and ks_env_root_font_readers consumes the typed property view. |
| calculation | ks_calc_substitution resolves safe-area terms and ks_calc_environment_lookup samples comparisons with the projected fields and rectangles. |

The only missing compiler capability is constant evaluation of a
generated binding. Rect::new and Env::new lose const fn in the
disposable bridge. These two constructors span 32 source lines and
hold back the 936-line env.rs row. The three-line repro/zero.lsrk
built on the pinned compiler. Compiling repro/zero.rs reported

```text
error[E0015]: cannot call non-const function `laser_ks_env_zero` in constant functions
```

The lead reconciled the line counts and removed cells.rs from
the waiting lists. [NOTES.md](NOTES.md) identifies the six
entries to clear for env.rs and the aggregate paths to refresh.
It also records the storage ledger discrepancy. The group join
retrieves the twelve rows from the crate ledger in scratch.
[BLOCKERS.md](BLOCKERS.md) includes the reproducer and diagnostics.

## Archive audit

The [research log](research.md) gives the commands and earlier failures. These are group results on Linux x86-64. macOS arm64 remains untested.

1. The live K_PIN and laser --version agreed on 3214567e, superseding 378c10b8 in the initial instructions. Rust 1.100.1 matched 5,241 records and 1,000,000 generated cases. The findings list has two false alarms for style. Every binary32 literal is typed.
2. The [archive checks](archive.json) ran without Git metadata. Reports go to the target directory. The extraction retained all 85,500 files and links with identical content and modification times.
3. The [standalone build](build.json) passed without RUST_TREE. Both native64 and wasm32 had 9,300 approved sites and 4,184 residual checks in 1,748 functions, 1,006 verified.
4. The [runtime checks](evidence.json) detected 40 binding skips and 57 original-body substitutions. Both builds passed 153 style, 30 SVG and 279 [Forma](dependent.json) tests. SVG reached no group binding. Forma reached three and failed 207 tests with ks_env_new skipped.
5. The [ledger](coverage.csv) matches wc -l and the assignment. Each path has one group owner plus the lead's aggregate entry. Neither file is a test. The evidence takes both tool versions from the commands.
6. Vectors exercise error precedence, strict-inset panic text, capacity, offsets and rounding. Each float mode passed 16,384 cases by bits except NaNs, which matched by class. Only the inline comparison reported payload differences, in 13 results.
7. All 148 tests passed on native O3, ASan/UBSan, Pilot and Node Wasm. They rejected 164 named faults. The two changed units rejected 78 of 80 samples. Across 13 units the ledger records 482 refusals, 21 [equivalences](mutation-survivors.tsv) and zero timeouts.

The offline repository check passed all 22 validation tests and
the reference scan of 337 LLP documents. The mutation ledger
verified 503 samples against 192 input hashes.

The [release benchmark](baseline.json) measured nine pairs of
140,000 calls. The stock and integrated medians were 62.17 and
210.95 ms. The median paired change was +255.67%. Maximum RSS
was 3 MiB for each. The repeated stock median was 97.98 ms.
The spread on this shared host limits timing precision.

The bridge chunks rectangle and font copies. Text parsers still
take one u32-sized slice. The generated binding checks the length
and refuses overflow. Inputs of 4 GiB or more were not tested.
The historical ledger and crate-wide coverage belong to the lead.

## Earlier failures

The first clean archive exposed a Git dependency. The driver now
checks the installed compiler's version. The first memory probe
included Python's resident pages and was replaced with a separate
timer. The research log gives the measurements and full diagnostics.

```text
fatal: not a git repository (or any parent up to mount point /var/cache)
```

The first parallel Forma overlay passed 278 tests and failed one
wall-clock assertion. Both complete suites passed with one test
thread and the original assertion. The failing binary reported

```text
test export_dials::a_baseline_whose_references_multiply_is_refused_quickly ... FAILED
test result: FAILED. 224 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.59s
assertion failed: started.elapsed().as_secs() < 5
```

The earlier replay, mutation, parser and harness failures and
their fixes remain in research.md and BLOCKERS.md. One automatic
approval review rejected an attempt to delete the earlier failure
JSON with rm -f. That output was moved to scratch for retention.
