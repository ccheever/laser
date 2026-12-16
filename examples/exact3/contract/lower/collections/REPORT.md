# Contract lowering collections

The group is partially integrated at Exact3 fa6a2bcc with Laser
3214567e and Rust 1.100.1. The seven paths assigned to this group
contain 3,580 physical lines. A rung describes evidence for the
claimed behavior. A partial row's line count includes the remaining
Rust work.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 | 7 | 3,580 | Two partial source files (1,693 lines) and five replayed test files or modules (1,887 lines) |
| 2 | 0 | 0 | |
| 1 | 0 | 0 | |
| 0 | 0 | 0 | |

## Audit follow-up and integration at 31a620780c

No production file is complete. All seven paths have unique rows.
[The audit response](AUDIT-RESPONSE.md) gives the reproductions for
G1–G3 and the additional observations. [Research notes](research.md)
explain the depth regression and the separate 28-case comparison.

* 0e2fd74be0 added the offset and signed-zero controls. Both M11
  and M5 survived prior focused tests and now fail. M8 is equivalent
  on interned types and fails the new malformed raw loan.
* 172c84f0d4 replaced recursive projection after a stack overflow
  at 4,096 negations and routed all margin verdicts through K.
* 6d4d85a4f4 refreshed nine older samples and the changed assembler.
  Of 400 new faults, the fast stage refused 394, five were equivalent
  and one timed out. The timeout remains recorded. A separate empty
  search now rejects it. The other 338 rows match the previous commit
  at integration byte for byte. Across 738 rows there were 710 initial
  refusals, nine later refusals, 18 equivalent changes and one timeout.
  Six independent changes to the recorded inputs each failed pin
  verification. All 19 files now have compiler 3214567e pins.
* 2c8ebb7751 added the hosted syntax and type operations. All 51 cases
  in the four original suites now exercise K. Of these, 40 reach the
  lowerer and 11 return upstream. The formerly missing cases include
  an action loop, recursive write, two formatter calls, refresh and
  second read. All five tests in origin/work.rs also ran through the
  alternate helpers, alongside three account work cases.
* d742b964ca supplies the updated parent build hook and two remaining
  dependency probes. 2ea49e2416 records coverage and clean evidence.

### Clean verification

I ran the default `./check.sh` from a fresh export of 2c8ebb7751
with the lead and base 007, using offline locked Cargo, two workers
and the pinned Exact3 tree. This run completed on Linux x86-64.
The check used the compiler cache and cached reference dependencies.
A Rust-free build produced byte-identical K source and native archive.
The hosted services also built without Rust and matched the source
used in the integrated run. The 73 copied upstream files matched their
published counterparts byte for byte.

| Check | Result |
|---|---|
| Reference harvest | 51 cases, 169 calls, 139 distinct inputs, 408 matching vectors |
| Generated comparisons | 17,000,000 group cases and 6,000,033 theme and margin cases, zero mismatches |
| K replay | 464/464 each on optimized native, ASan/UBSan, Pilot and wasm32 |
| Faults in the default check | 82 named and 10 supplemental faults rejected |
| Binding skips | 103 hosted and 6 additional style skips rejected |
| contract-lower | 205 original and 16 additional passed, 3 ignored, 8,650 traced stage events |
| exact-engine-origin | 177 passed including the doctest, 2 ignored, 2,145 traced stage events |
| npm run check | 22/22, issue format passed, 337 LLP documents, 2,475 references |

| Lean build | Approved | Active checks |
|---|---:|---:|
| Entry verification | 1,538 | 868 |
| 30-module native library | 6,997 | 3,378 |
| wasm32 replay | 9,105 | 3,591 |
| Hosted upstream services | 2,966 | 3,548 |
| Combined 636-file parent with the helper | 38,730 | 22,772 |

The builds overlap. [Main evidence](evidence.json),
[theme evidence](oracle/theme-evidence.json), [hosted services](oracle/providers.json)
and [case traces](oracle/reach.tsv) record the runs. The latest draft
insertion measurement was 8,856,544 ns at 64,000 rows. The paired
timing and memory baseline below covers only the port diagnostic.

### Failures and handoff

The old parent helper produced LSR0202 and LSR0203 on ks_scale_column
and ks_scale_evaluate. The params group supplies both. The new helper
checks the definitions and excludes duplicate imports. The lead still
needs to apply the [parent hook](NOTES.md) before import_records.
Only the combined library build has been verified with this hook.

Initially the exclusive-arms test passed when cs_p_statement_close
was skipped. The new statement_boundary witness fails that skip on
a missing newline. A standalone trace invocation without BUILD raised
IndexError. Repeating it with the build directory succeeded. A separate
height experiment initially gave rustc E0463 for contract_lower because
only rlib directories were passed. Including the macro directories
allowed the 28 additional comparisons to run. The old recursive syntax
bridge aborted with a stack overflow. Its replacement passed the deep
regression and every hosted case.

Two requested producers still give LSR0102 in `python3 -B repro/probe.py`.
Both are port dependencies. The account and paged writers are present.

* **collection.rs** needs ks_style_theme_bind for active dynamic mode
  values and callbacks. Rust supplies syntax projections, scope and
  composite inference, folding, class partition and pairing, mixed
  and relative codecs and remaining diagnostics.
* **origin.rs** needs cl_lower_body to own the typed Plan generation
  from checked expressions through admission. Rust supplies general
  expression assembly, type state, account finalization, publication
  and remaining diagnostics.

The earlier results below are historical. The current counts and open
dependencies are the ones above.

## Plan admission and kernel style at aa4e82d684

**No row was raised.** Both implementation rows remain partial at
rung 3. [NOTES.md](NOTES.md) lists the exact shared operations and
lifetime requirements still open.

* **collection.rs** (30d930cab0) now admits pending code with
  cl_admit_pending. The live pool and its indexed ranges are distinct
  inputs. cl_admit_bindings validates the original batch and returns
  a private PlanRange. K selects host columns, reads scale values,
  scans whole names, groups substituted operands, evaluates the math
  and converts point margins. Rust still provides the live node and
  builder, syntax and type projections, composite inference, conditional
  class pairing, template folding, theme callbacks, mixed and relative
  codecs and some diagnostics.
* **origin.rs** (8d57ac5f93 and d748b9dc08) uses PlanAsm to emit calls,
  local instructions and records, patch branches, append Return and
  intern the finished record. Status and write fragments are installed
  unchanged. Rust supplies general checked expressions, live types
  and fields, the account finalizer and final CollectionPlan admission.
  The published account and paging writers need the same typed Plan,
  declarations and sites as the original builder.
* The other pending cases still need file parsing and expansion in
  origin_lowering.rs, printing in origin_set.rs and served_lowering.rs,
  and refresh and second-read diagnostics in served_lowering.rs.
  The five probes in repro produced the expected missing-function
  diagnostics. Both typed writer signatures were present.
* The 592-file parent library built with collections/oracle/linked.py
  applied before import_records. The parent driver still needs this call.
  A direct import initially failed with LSR0203 on duplicate base
  exports and private type names. The group helper checks common
  layouts, stages the kernel bundle separately and includes the
  missing Plan initialization and reader declarations.
* The first comparison returned 92.2px for a depth-limited name that
  should fail. It also exposed four terminal radii rendered as 0px
  instead of 0ch. Both now match the reference. Skipping point
  conversion alone still passes the original virtualized-list regression
  because the host retries the value. The grouped-sum test checks the
  result before that retry. I added it during the full check and ran
  the updated theme step separately on the same instrumented library.
  All six resolver skips failed. The original virtualized-list test
  separately rejected skipping column selection and scale lookup.
* The 51-case reference supplied 169 calls and 139 distinct inputs.
  All 408 committed vectors matched. All 22,000,014 generated cases
  passed, including a million complete records with forward jumps,
  a million scale expressions and a million StyleValue point checks.
  The regular suite used the two-worker Cargo setting with cached
  registry artifacts. The standalone build without Rust tree variables
  produced identical K source and native archive.
* Lean certified 1,537 of 2,405 entry sites, 6,960 of 10,325 in the
  30-module native library and 35,055 of 55,538 in the parent build.
  The remaining 868, 3,365 and 20,483 checks stay active.
  Repository checks passed 22 tests, issue formatting and 2,375
  references across 337 LLP documents.
* Only bodies, session, metrics and assembly were swept. Of 160
  attempts, 150 failed the initial probe. Explicit mutations then
  failed on an empty indexed span and a three-word class header.
  Eight changes preserve the observable result. No new sample timed
  out. The full ledger contains 738 attempts, including 710 initial
  refusals, nine later targeted failures, 18 equivalent changes and
  one historical timeout.

* The first full run stopped in oracle/wasm.js with
  `laser_test_cl_col_publish_rows: undefined !== 1`. The binding
  allocation grew linear memory from 524,288 to 589,824 bytes,
  detaching the old typed view. The call returned status 0 and wrote
  1 at the original address. Reading the current view passed all 464
  cases on that same Wasm binary. The complete check was restarted
  with the corrected reader and the extra resolver bypass tests.
* The fresh run passed 464 tests on optimized native, ASan/UBSan,
  Pilot and Wasm. Lean certified 9,052 of 12,629 Wasm checks, leaving
  3,577 active. All 80 named mutations failed their expected tests.
  All 89 binding skips and eight supplemental guard changes were
  rejected. The assigned-case trace table matched.
* Hosted contract-lower passed 205 original cases and 13 additional
  probes with three ignored. exact-engine-origin passed 177 including
  its doctest with two ignored. The suites traced 8,650 and 2,145
  stage events. See [the full evidence](evidence.json) and
  [the theme comparison](oracle/theme-evidence.json).

## Earlier standalone audit and continued work

F1 was the sole finding. The group at 03cc742837 stopped during
staging with `ModuleNotFoundError: No module named 'cli'`. I reproduced
that error with PYTHONPATH unset. Commit b8525c6067 isolates the
imports of the lead's Python helpers. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
gives the reproduction and explains the earlier change in 4a78960da7.

I ran the full command from a clean Git export of the lower tree and
base snapshot 007 at 42a030fc27. PYTHONPATH, CL_LOWER, LANE_ROOT and
LANE were unset. Cargo reused cached registry packages and the pinned
reference cache. The hosted workspace built its own local crates.
All sixteen oracle and probe Python files parse with the Python 3.9
grammar. This run used Linux x86-64. I did not repeat the Mac run.

**No row was raised.** All seven paths are unique in the port's
coverage files and their line counts match Rust. All 19 shared base
files match 007. All 12 vendored contract-types files match their
owners. The coordinator's stale-base list has no entry for the group.

* Collection uses the first matching attribute. Origin uses the last
  matching estimate even when an earlier estimate is numeric and the
  last is not. Both now ask K for the attribute ordinal and read
  numeric literals through the document service. The new selector
  ran in 106 original lower tests. Rust still owns the syntax and frame
  projections, composite inference and folding, style evaluation,
  composite assembly, some diagnostics and typed Plan publication.
* The remaining integration cases need parsing and expansion in
  origin_lowering.rs, source formatting in origin_set.rs and
  served_lowering.rs, and the final refresh and second-read errors in
  served_lowering.rs. See [the requests](NOTES.md) and [the probes](repro/).
* The 51-case reference supplied 169 calls and 139 distinct inputs.
  The 408 vectors match byte for byte. The generated total is 20,000,014
  inputs. The new million sequences each compare two search directions.
* The sweep covered all 18 mutations offered for selection.lsrk and
  rejected all 18. The other sixteen production files and their tests
  and vectors are unchanged. Their 640 samples keep the original pins
  and include one historical timeout. Of the 658 stored attempts, 636
  failed the initial probe, seven more have targeted failures and
  fourteen preserve the observable result.
* Lean certified 1,495 of 2,350 entry sites with 855 residual checks,
  3,218 of 4,663 in the 24-module native build with 1,445 residual
  checks, and 31,841 of 50,112 in the combined library with 18,271
  residual checks. The parent manifest has 557 files including all
  seventeen collections modules.
  Wasm certified 5,186 of 6,792 with 1,606 residual checks.
* All 458 tests passed on native optimized, ASan/UBSan, Pilot and
  Wasm. All 70 explicit K mutations failed named tests. Each of the
  81 binding skips failed its selected test. All eight supplemental
  guard mutations also failed their expected tests. The original draft test
  rejected skipping cl_col_attribute. The per-case traces matched.
* Hosted contract-lower passed 205 original cases and 13 additional
  probes with three ignored. exact-engine-origin passed 177 including
  its doctest with two ignored. The two suites recorded 8,650 and
  2,145 stage events. A separate Rust-free build produced byte-identical
  K source and native archive. Repository checks passed 22 tests,
  issue formatting and 2,305 references across 337 LLP documents.

## Earlier checked file, scope and lowering services

**No row was raised.** Commit 4a78960da7 covers the 912-line
collection row. Commit c3e3095c77 covers the 781-line origin row.
Both remain partial at rung 3. Commit d258d80a6c records the samples
and targeted checks. The group now uses the seven shared interfaces
in the lead's request. See [For the lead](NOTES.md) for the loans
still required from entry and the frontend.

* **collection.rs** uses K to traverse a projected file or ordered
  attributes, identify function bodies, read literal bits and authored
  flags, resolve lexical names, read item keys and fields, filter
  classes and admit checked bodies under one lowering generation.
  Rust projects the syntax and frame contents. General inference,
  folding, conditional class pairing, bound style evaluation and some
  refusals still run in Rust.
* **origin.rs** uses the checked lexical, field and type readers for
  scoped loads, operands, optional carriers and entity spellings. K
  selects the directional conversion on each compiled write argument.
  The builder returns the code ID for a complete body before K admits
  it. The bridge still reconstructs a private region per completion.
  Rust owns composite expression assembly, the live Plan and sites,
  account callbacks, diagnostics and final publication.
* **origin_lowering.rs** needs file parsing and expansion for two
  cases covering 33 lines. **origin_set.rs** needs a printer for one
  four-line case. **served_lowering.rs** needs the printer and final
  refresh and second-read errors for three cases covering 22 lines.
  Earlier K calls in two of those cases do not prove the final error.
  The probes in repro/ reproduced five missing producers and confirmed
  that both account and paged writers require typed Plan inputs.

### Checks

* The original 51 cases produced 169 calls and 139 distinct inputs.
  The 408 reference vectors were byte-identical to the committed file.
  With 49 private cases the suite has 457 tests. The generated inputs
  include one million each for lexical lookup, keys, fields and
  conversions, in addition to the earlier 15,000,014 comparisons.
* Lean certified 1,491 of 2,346 entry sites with 855 residual checks.
  The 24-module native build certified 3,214 of 4,659 with 1,445
  residual checks. Wasm certified 5,167 of 6,773 with 1,606 residual.
  A second build with LANE, LANE_ROOT, RUST_TREE and EXACT3_BASE unset
  produced the identical joined K source.
* All 457 tests passed on native optimized, ASan/UBSan, Pilot and
  Wasm. All 19,000,014 generated comparisons passed. All 68 explicit
  mutations failed named tests.
* The six changed production files received 240 sampled faults. The
  initial probes rejected 225. Six more failed targeted tests. The
  [equivalence table](mutation-survivors.tsv) explains the remaining
  nine. No new sample timed out. The 400 unchanged samples retain their
  original compiler pins and one historical timeout. The supplemental
  gate checks all six newly caught faults and two earlier guards by
  injecting one fault per run. It requires the corresponding test to
  fail and the baseline to pass.
* Hosted contract-lower passed 205 original cases and 13 additional
  probes with three ignored. exact-engine-origin passed 177 including
  its doctest with two ignored. They recorded 8,650 and 2,145 stage
  events. The [per-case traces](oracle/reach.tsv) were unchanged.
* All 80 binding skips failed their selected tests. The original lower
  cases reached the syntax entry in 95 tests, key decoding in 52,
  scope resolution in 18, checked field lookup in 46 and coercion in
  23. The five new skips use original reveal and draft tests. The
  parent installer staged the lexical projection and its lowering,
  action, Work and Plan changes in a separate scratch check.
* Repository checks passed 22 tests, issue formatting and 2,305
  references across 337 LLP documents. The parent comparison for
  color/common.lsrk now passes. All sixteen production files appear
  in the 556-file parent manifest. The combined native library built
  with 31,837 of 50,108 sites certified and 18,271 residual checks.

### Failures during development

* The standalone join hit duplicate ClTypedBody imports and duplicate
  base_compare, base_scalar and base_validate native symbols. Imports
  now merge by module. The inherited module exports only the partition
  entry. The first focused checked-job probe lacked ClJob and ClTyping.
  It now includes these implicit dependencies.
* The first full run stopped at mutation 4 with LSR0202 for an unused
  CtCheckedExpr. The second stopped at mutation 6 with LSR0203 for a
  missing CtInferred. I stopped both remaining Cargo builds when their
  mutation check failed. The focused join keeps the inferred return
  type of ct_ty_find and includes CtCheckedExpr when the test names it.
  The next run reused cached registry packages in a fresh hosted tree.
* The first supplemental test used document.lsrk as its own file name.
  This shadowed its import and produced LSR0102, LSR1005 and LSR0203.
  The scratch tests now use a test_ prefix.
* The first session and lexical probes left undetected changes to
  empty inputs, capacities, metadata and list item decoding. Adding
  those boundary cases brought the final samples for both files to
  40 rejections each.
* The full run reported a deprecation warning for AtomicU32::fetch_update
  in the hosted generation allocator. After changing it to try_update,
  I reran both hosted suites against the same K library and repeated
  the per-case audit and 80 skips. All matched the recorded evidence.
  This follow-up changed only the Rust adapter.

## Earlier shared services and compiler update 7

Neither partial row was raised. Commit aa63bb5e89 covers collection.rs
first. Commit fabb3d5d29 then covers origin.rs. The group imports all
six services identified by the lead. [NOTES.md](NOTES.md) specifies
the remaining provider requests.

* **collection.rs** uses K for kept class lookup and inline overrides,
  attribute visits, authored margin spans and row references, theme
  defaults and mode variation, paired function bodies, simple checked
  expressions and keep-mounted binding publication. Rust still owns
  the checked syntax projection, inherited and conditional style
  expansion, kernel evaluation, inference, folding and some errors.
* **origin.rs** resolves arguments under their write using K visits and
  schema field IDs. K emits complete simple subjects and removal
  arguments and appends checked leaf instructions through the live
  assembler. The host still supplies complex expressions, coercion,
  code interning, job state, typed Plan admission and account callbacks.
  The two additional Plan writers need the same live tables.
* All 19 shared base files matched 007. The merge of e8e8008207 left
  the current K join and its sibling modules byte-identical. The
  parent installer accepted the new adapter in scratch. The parent
  library could not be assembled because its controls vendor check
  reported `unreviewed vendor difference` for color/common.lsrk.
  This result covers the standalone group.
* The entry verification certified 1,448 of 2,265 sites with 817
  residual checks. The native library with all eleven modules certified
  2,662 of 3,600 with 938 residual. The Wasm suite certified 4,412 of
  5,496 with 1,084 residual. Each laser test invocation names one
  nonempty file. The updated multiple-file behavior adds no test here.
* The 51-case reference recorded 169 calls and 139 distinct inputs.
  The 408 reference vectors and 44 private tests passed on native
  optimized, ASan/UBSan, Pilot and Wasm. The generated total was
  15,000,014 comparisons. In addition to the earlier twelve families,
  each of the mode tables, bodies and fragments had one million cases.
  The [per-case table](oracle/reach.tsv) was unchanged.
* The 60 explicit mutations each failed a named test. Only the four
  new production files were swept. Of 160 sampled faults, 151 failed
  the standard probe, two failed the separate first-append refusal
  test, and [seven preserved the result](mutation-survivors.tsv).
  The earlier 360 samples retain their original compiler pins and
  include one timeout. The extra refusal checks ran separately from
  the full check in this run. The default script now invokes them
  after the main driver.
* The hosted suites passed 205 original contract-lower tests and
  13 additional probes, with three ignored. exact-engine-origin
  passed 177 including its doctest, with two ignored. The two suites
  traced 8,650 and 2,145 stage events respectively.
* All 75 binding skips failed their selected tests. Of the original
  lower tests, 23 reached both new write calls and 46 reached body
  emission and commit. The live-list probe checked the Plan bytes,
  paired function lookup and keep-mounted binding. The harness ran
  that same source through the original reference.
* The separate build with LANE, LANE_ROOT, RUST_TREE and EXACT3_BASE
  unset produced the same staged K inputs. The repository checks
  passed, including 22 tests, issue formatting and 2,288 references
  across 337 LLP documents. The five missing producers in repro/
  each gave the expected LSR0102. The probe verified that both
  account and paged writers take typed Plan data.

### Issues encountered during this update

* The first standalone shared join reported duplicate base_Decimal
  and later a duplicate native cl_next_local. Staging the emitter
  closure with only its two entry points public fixed both. A Lean
  cutpoint failure in cl_col_class was resolved by splitting the
  declaration and kept-row loops.
* Rust reported `missing documentation for a method` for the builder
  bridge. It now documents its intern operation. During development
  a changed entry list tripped `binding list drift`. The updated
  registration and fresh archive passed the bypass check.
* The first focused session sweep lost the implicit ClFunctionRef
  import. Its results were discarded. The next sweep left six
  survivors. Empty and malformed planes and trailing IDs are now
  covered. The final session sample has two equivalent survivors.
* The first merge attempt encountered uncommitted dependency probe work.
  Commit d5b71546ab preserved the changes before the merge.

## Update 6 history

The full unchanged run passed first. Commit 87720b5b18 records 389
reference vectors, 421 tests on each backend, ten million generated
comparisons, 50 explicit faults, 56 binding bypasses, 205 original
lower tests, 12 extra tests and 177 dependent tests. The native
and Wasm Lean counts were 1,052/1,659 and 2,410/3,132.

No row was raised. Each changed file gained narrower evidence.

* **served_lowering.rs** gained real upstream K row, field, write and
  mutation checks. The integration overlay uses 12 unchanged files from
  contract-types. The public Rust tests are unchanged. Of 32 tests,
  24 reached lower K, seven reached only upstream K and one only
  formatted. Rust still produced two of the seven earlier refusals.
* **collection.rs** now emits 33 errors in K, including estimates,
  flow, nesting, templates and insets. The bridge translates static
  IDs and spans and supplies type display text. Scope inference,
  template folding, class expansion, style calls, vocabulary and
  some remaining error formatting still run in Rust.
* **origin.rs** now builds the symbol table in a K Arena of ClColSymbol
  rows. K resolves field order and both directions of result slot
  ownership. The bridge dropped its symbol HashMap and its persistent
  vector of cloned writes. It still keeps the declaration, subjects,
  typed Plan storage, expression assembly, account callback and
  ordinary, account and paged admission.
* **origin_lowering.rs** gained a K write check on the recursive case.
  The recursive refusal still comes from Rust expansion. The loop
  test stops in the parser. **origin_set.rs** retains a printer-only
  case. Neither test file qualifies for whole-file replay.

## Evidence at c0dafaa69e

* The Linux x86-64 archive built with LANE, LANE_ROOT, RUST_TREE and
  EXACT3_BASE unset. All 88 group files retained their contents,
  permissions and modification times. The joined and native sources
  and the shared types were byte-identical to the full run. Python
  3.9 and macOS arm64 were unavailable. See the historical
  [audit response](AUDIT-RESPONSE.md) for F1–F7.
* All 19 shared base files matched published snapshot 006.
  The parent joined 290 files including all nine production modules.
  Its release library built with 15,790 of 25,246 sites certified.
  Each of the seven Rust paths occurs exactly once across the port.
* The standalone library certified 1,294 of 2,005 sites. The 711
  retained checks cover 359 nonlinear or wrapping expressions, 320
  missing certificates, 19 untracked fields, five calls and eight
  checker mismatches in base_shortest. Wasm certified 2,760 of
  3,597 sites and retained 837 runtime checks.
* The reference harness passed 51 tests with 169 parse and format
  calls and 139 distinct sources. It kept the 389 earlier vectors
  and added 13 diagnostics and six name batches. All 408 vectors
  and 35 private tests passed on native optimized, ASan/UBSan, Pilot
  and Wasm. Of 51 tests, 40 reached lower K, eight reached upstream
  K alone and three reached neither. See [reach.tsv](oracle/reach.tsv).
* The two seeded generators passed 12,000,014 comparisons. Each of
  twelve families received a million samples. They cover reach
  syntax and errors, GraphQL names, fetches, field pointers,
  declaration selection, drafts, reads, name batches, theme lookups,
  aliases and narrowing. The extra 14 compare exact bits in both
  numeric positions for ±0, ±infinity, NaN and ±subnormal.
  Inserting 64,000 distinct draft keys took 6.335 ms. All IDs were
  then checked in reverse order.
* Every one of 53 explicit mutations produced a named failure.
  [The sample](oracle/mutations.tsv) retains seven unchanged modules
  on 9d7587d8 and adds two on 335a4d45, with hashes in
  [mutation-pins.tsv](oracle/mutation-pins.tsv). Of 360 samples, 355
  were refused, four were equivalent and one earlier binary search
  mutation timed out. The two new modules rejected 78 of 80, with
  [both equivalences documented](mutation-survivors.tsv).
* The hosted run passed 205 original lower tests, eight additional
  Work replays and four binding tests. Three were ignored. The
  dependent exact-engine-origin passed 177 including its doctest,
  with two ignored. The suites traced 8,649 and 2,145 lower
  stage events. Each of 65 individual binding bypasses produced
  a traced skip and a failing test.
* The repository's npm run check passed the budgets, 22 tests,
  issue format and 2,169 references in 328 LLP documents.

The [335a4d45 benchmark](oracle/bench-335a4d45.txt) ran nine
alternating pairs of 50,000 no-port diagnostics. Median elapsed time
was 4.663 ms in Rust and 9.399 ms through K. Joint peak child RSS was
10,752 KiB. These measurements cover the diagnostic path alone. The shared
machine was running other builds during the benchmark.

## Remaining dependencies

The five [minimal consumers](repro/README.md) each report LSR0102
on the current compiler. The lane BLOCKERS.md gives exact ranges.
The old draft and short-buffer compiler failures now build, with
8/25 and 21/23 sites certified respectively.

| Rust file | Missing capability | Blocked lines |
|---|---|---:|
| collection.rs | Checked style session with bound theme and scope | 456 of 912 |
| origin.rs | Entry's typed Plan generation through publication | 347 of 781 |
| origin_lowering.rs | Action expansion and loop parsing | 33 of 478 |
| origin_set.rs | Contract formatter | 4 of 157 |
| served_lowering.rs | Contract formatter plus final refresh and second-read errors | 22 of 982 |

Source counts estimate the regions needing upstream data. Test counts
include the bodies whose final answer still needs Rust. Only the two
format tests and the parser case have no traced K stage. cl_expr_code
is available for checked rows, but it does not own the generation.
The ordinary Plan writer also expects an existing typed K Plan.
The account and paged writers are now in plan/account. Both consume
typed Plan tables, declaration and write sites owned by the entry job.
The cursor's action parser alone does not provide cs_parse on a file.

## Earlier failures and recovery

* After introducing the contract-types overlay, both a fresh reference
  run and a repeated hosted build reported `error[E0463]: can't find
  crate for contract_types` and the same error for contract_analyze.
  Cargo had reused artifacts linked to a different external ABI.
  The reference now has a separate target and every hosted build gets
  its own directory. The clean reference regenerated all old vectors.
* First sweeps reported `35 refused, 0 timed out, 5 SURVIVED` for
  refusals and `36 refused, 0 timed out, 4 SURVIVED` for symbols.
  Additional tests distinguish both axes, list versus other tags and
  inconsistent result counts. The repeated sweeps rejected 40 and 38.

* An initial mutation removing the short-table guard timed out. A
  bound on the collision loop and a duplicate-key case fixed this.
  Oversized counter slices and gap constraints also needed tests.
* The first binding test for malformed field metadata reported
  `left: 4294967295, right: 5`. The path ABI returns CL_NONE for
  malformed rows. The assertion now checks u32::MAX. No upstream
  test or committed reference answer changed to accept that result.
* The first bypass run had 32 test failures and 21 missing calls with
  passing assertions. Ten existing tests distinguished those defaults.
  An additional refusal and output case covers the remaining eleven.
  The current gate requires an actual failure for each bypass.
* The first direct harness link reported
  `error[E0463]: can't find crate for contract_lower`. Cargo artifact
  lookup now includes proc-macro paths. A later attempt to reuse an
  old scratch artifact reported `extern location for contract_lower does not exist`.
  Regenerating the reference through Cargo fixed it.
* One queued reference build was stopped for the carrier expansion.
  It printed `Blocking waiting for file lock on build directory` and
  `unexpected exit -15 for cargo`. An early release build was also
  interrupted. Both the final full check and benchmark exited zero.
* An empty slice in a private test produced
  `[LSR1003] aliasing conflict on rows: cannot acquire Exclusive access while Shared lock (from 31655..31673) is active (Law 1)`.
  The probe reported `the command does not pass on the unchanged copy`.
  Borrowing the empty input from the immutable events fixed it.
* The original joined draft loop reported
  `Lean certify gate failed on collections (337 residual site(s)): function 96 failed Lean cutpoint check`.
  At the earlier pin the extracted draft reported
  `Lean certify gate failed on draft (25 residual site(s))`.
  The checked-in equality helper avoids the failure.
* The first mutation sample had nine survivors. A changed sample
  exposed two more. The tests now cover exact capacities, malformed
  caches, frames, key lengths and margin guards. oracle/mutations.tsv
  records the final sample.
* An archive run at 4a91675f6 reported
  `wasm32 Lean certify gate failed (2107/2795 sites Lean-certified)`
  in test_cl_col_port_capacity at the loop on line 4072. Extracting
  cl_col_short_buffers kept all 72 iterations. The lane BLOCKERS.md
  includes the reduced reproducer.
* During this audit a new test reported
  `[LSR1003] aliasing conflict on names`. Initializing the array
  before borrowing an empty slice fixed it. Another reported
  `FAIL test_cl_col_flow_edges` on all three engines. The key
  refusal (20) precedes the invalid option (26). The test now
  checks both outcomes with and without the key.
* The first 40-fault samples exposed missing assertions for mismatched
  span coordinates, invalid operations with short buffers, non-set
  key packing, column bounds and adjacent decoded path prefixes.
  The affected modules were resampled after adding the tests.
* The independent macOS rerun encountered
  `TypeError: zip() takes no keyword arguments` under Python 3.9.
  Explicit arity validation and positional zip replace strict zip.
* The first new seed timed out on a modified merge loop and another
  run stalled in a forced collision. A fixed run count and a bounded
  probe loop address those cases. A superseded actions run was
  stopped and repeated after the change. The final timeout changed
  `while lo<hi` to `while lo<=hi` and prevented binary search progress.
  The original loop terminates and the full replay passed.
