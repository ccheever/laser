# Apple tool diagnostics handoff

The six assigned files cover 1,229 lines at Exact3 fa6a2bcc. This run
used K 9d7587d8 and rustc 1.100.1 on macOS. K owns failure construction
and rendering, command parsing, dispatch, output order and exit policy.
The host projects public Rust types, performs requested OS operations
and calls the existing product, build and launch owners. The library
entry points still need the simulator envelope decoder.

| Highest rung | Files | Rust lines | Coverage |
| --- | ---: | ---: | --- |
| 0 | 1 | 256 | lib_tests.rs awaits the selection style provider |
| 1 | 0 | 0 | |
| 2 | 5 | 973 | 451 complete, 299 partial and 223 replayed |
| 3 | 0 | 0 | The full library fails the pinned Swift ratchet |
| 4 | 0 | 0 | |

The complete source rows are failure.rs and main.rs. The partial source
row is lib.rs. Both failure_tests.rs and main_tests.rs have input replay.
The Swift failure keeps all rows below rung 3.

## Checks

* Native release Lean approved 1,171 of 1,665 sites. The Wasm replay
  build approved 2,389 of 2,901. Residual checks stay active.
* All 240 Rust vectors and 61 private assertions passed under optimized
  native, ASan/UBSan, Pilot and Wasm. Seven optimized comparisons each
  matched one million generated inputs. These covered app names and
  paths, command refusals, successful dispatch, terminal values, lossy
  UTF-8 and the compiler's Display and Debug formats. Recording child
  callbacks captured successful requests without building products.
* All 29 targeted changes caused assertion failures. The final
  kmutate sample rejected 144 of 144 changes across 12 handwritten
  implementation files. The earlier sample missed two cases in
  process.lsrk. New tests caught both on rerun.
* Both CLI streams and exit status matched on 33 invocations after
  fixing argv[0] and normalizing elapsed digits. All 16 injected early
  returns broke the adapter probe. The qualification and limit probes
  exercise their APIs directly.
* The nine assigned library tests and four binary tests passed. The
  plain-label case exercises only external Rust providers. The three
  Windows prebuild inputs reached K dispatch. Host enforcement and
  resident prebuild were unavailable on macOS. Signal zero replaced
  TERM after argument checks to avoid signaling unrelated PIDs.
* The macOS dependent passed 128 tests in 14 suites with 77 ignored.
  The iOS pool and exchange subset passed 26. An earlier unfiltered
  iOS library attempt passed 43, failed two and ignored 38. A shorter
  scratch path resolved the SUN_LEN failure. The simulator target still
  lacks the Rust standard library (E0463).
* The full Apple library passed 424, failed one and ignored 43. This
  includes the nine selected library tests. The same test failed on
  the pinned Rust baseline. Both Cargo exits were 101. The default
  checker wrote evidence.json and exited 1.
* Median time for 1,048,576 classification calls was 1.007 ms in K and
  0.561 ms in Rust. Peak process RSS was 4,734,976 bytes for both arms
  together. Raw paired observations are in oracle/pairs.csv.

The isolated production build succeeded with an empty cache and no
Rust source tree. All eight vendored files and the three Rust tests
matched their sources byte for byte. The repository check passed
budgets, 22 cap tests, issue formatting and reference validation.

## Blockers and follow-up

The failing test is
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.

    Swift has 23066 lines, ceiling 23000; reduce its source

All 98 top-level Swift files match the pin. The Swift and ratchet owners
must resolve the discrepancy for rung 3. The 66 other integration
targets were outside the run. No live simulator execution is claimed.

The remaining lib.rs gap directly involves 9 of 299 lines. Raw JSON
syntax and typed Diagnostic rejection text must match serde. For
example, the K projection accepts an empty finding where Rust returns
“missing field `id`”. The adapter retains serde for this decoding and
typed projections of Request, Outcome, Receipt, Next, Diagnostic and
Artifact. See repro/qualification.lsrk and the Rust decoder control.

The plain-label case spans 17 of 256 lines in lib_tests.rs. Its six
plans call selection and stamp directly. The graph lacks the selection
style refusal provider, as shown by repro/style.lsrk. The lead also
needs the indentation rewrite in NOTES.md. The raw graph stops at
line 3029. The 107-source graph built with 3,684 of 5,486 checks
approved after normalizing indentation in scratch. The shared source,
vendor files and Rust tests were left unchanged.
