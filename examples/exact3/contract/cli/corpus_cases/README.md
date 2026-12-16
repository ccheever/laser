# Contract CLI corpus inputs

Run `./check.sh` here in the lane environment. Output stays under
`$CARGO_TARGET_DIR/cli-corpus_cases`. Keep the stock test files in Rust.
The observer links the normal contract library. It records each call
before returning its real result to the original assertions. A separate
process for each body keeps one panic from hiding later test inputs.
The five files contain the following observations at the pin.

| Test file | Cases | Source calls |
|---|---:|---:|
| audit_regressions.rs | 13 | 50 |
| it/corpus.rs | 35 | 394 |
| llp1245_wave2.rs | 9 | 46 |
| llp1248_wave1.rs | 2 | 33 |
| llp1249_record_updates.rs | 9 | 41 |
| Total | 68 | 564 |

The original flagship comparison aborts in the stock Slate formatter
on Shop's item-code/module.contract. The original process, assertion
failure and observed prefix stay in the evidence. A separate walk of
each of the 16 entries supplies 140 additional calls. It continues
visiting formatter inputs after an error, never substitutes a failed
format, and only compares a converted plan when every file converted.
Both Shop module declarations are refused. There is no converted
Shop plan at this pin. The checks do not credit a full-suite pass.

## What K checks

* Every source enters the syntax owner's lexer. Both ABI drivers
  compare full raw rows, logical tokens, locations, units, errors
  and payload bytes. The three-way tests use whole vectors for 701
  calls and the actual raw scanner for the three very deep expressions.
  The latter compare all 1,200,107 raw rows. Before compression the
  generator checks every repeated row against the affine pattern.
* The plan owner opens and saves the observed ordinary and snapshot
  plans byte for byte. The widget name is the snapshot entry. Four
  separate bake calls provide the input plan and one successful
  output. The collection reader admits each EXCL body and validates
  the account partition when present. Its writer rebuilds the inner
  frame and the outer account frame before the byte comparison.
* Scripted producer results drive the CLI compile state machine and
  diagnostic stores. Additional inputs cover the implicit app.ts
  package lookup, manifests, build output ordering, malformed static
  JSON, the app_text file walk, widget previews, edit byte ranges and
  resource publication. The app_text filter and the two static-file
  refusal branches are test-local until their production owners land.
* The mutation probes change file filtering, repair placement, diagnostic
  ordering, resource selection, resolved suffix handling, raw newlines
  and plan output. They require a failed comparison on every named case.
  A compilation failure is insufficient.

The Rust parser, checker, compiler passes, renderer used by stock
subprocesses, formatter, evaluator and runtime still supply answers.
The compile callback sequence models the published interface. It
does not measure private compiler pass order. This group claims only
test input replay, with no production source or rung 3 credit.

## Reproducibility

`oracle/observed.tsv` records process results, call counts and SHA-256
over each case's source and token frames and public result bytes.
The flagship directory enumeration can vary. Its per-call hashes are
sorted only for this index. The vector files preserve encounter order.
The test logs include the side inputs used by the extra checks.

`oracle/syntax` is copied from the syntax owner's oracle and source
order. `manifest.in` is the paths oracle's manifest comparison helper.
`collection.lsrk` is the plan owner's reachable production definitions
plus the test entry in `envelope.in`. Run `python3 -B oracle/projection.py`
to compare it with the original generator in a complete checkout.
The normal build uses the committed projection, the shared CLI schema
and the vendored K files. The collection wasm link uses a freestanding
C byte move for the overlapping copies emitted by clang.
