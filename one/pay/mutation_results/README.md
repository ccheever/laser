# First-match mutation evidence

Regenerate with `python3 -B one/pay/mutations.py`. Names can select individual
cases; existing compatible cases are retained. Inputs, initial outputs, minimized
outputs, proof diagnostics, build selection and hashes are in `results.json`.
Strong, bounds-only and build phases have distinct fresh caches. Expected
per-case proof statuses are asserted; timeout/unknown diagnostics are never
credited as proof rejection. Mutation libraries use ordinary build settings,
without `--whole` or a `LASER_TURNS` override. Every reader is generated into a
disposable directory by `variants.py`; no
incumbent reader is edited. Tool versions are in `../proof.native.json`.

| Mutation | Strong / bounds-only native proof | Bounded public replay |
| --- | --- | --- |
| Always end | Open / closed | Empty JSON string wrongly rejected; probe skips closing quote |
| Return start | Open / closed | A nonempty JSON string wrongly rejected; probe stops too soon |
| Last match | Open / closed | Accepted escape decodes to the wrong string |
| Omit control bytes | Open / closed | Raw control in a string wrongly accepted |
| Wrong start slice | Open / open | Wrong bounds and public rejection of a valid string |
| Overlong tail | Open / open | Both public doors replay the specific checked scanner index trap |
| Shared wrong predicate, contracts and block | Closed / closed | Checked block admitted, but raw control wrongly accepted |
| Harmless `<32` to `<=31` | Closed / closed | Checked block admitted; both public witnesses correct |
| Block-only missing control 31 | Closed / closed | Block differs and is rejected; scalar fallback behaves correctly |

“Bounds-only” removes functional postconditions and the functional loop
annotation. Executable statements and ordinary guards remain. The result is not
an assertion that every open obligation has a reachable counterexample. For
example, the last-match mutation also leaves its hit clause open because its
mutation invariant states bounds only; the actual replay violates the first-prefix
property and produces the wrong decoded value. Public
`probe` and `json_parse` calls replay the failures independently; parser successes
also go through public write/copy APIs so a wrong decoded value is observable.
The reference is Python JSON on these explicit small string inputs, with strict
UTF-8 decoding and non-JSON constants refused. This is not a full parser oracle.

Replays run in bounded subprocesses with core files disabled. Tool invocation
errors raise as harness failures; timeouts are incomplete, never kills. An initial
argparse-only provisional run was invalidated and replaced by real replays.
Successful results check unchanged input and zeroed cleanup. The tail classification
requires a successful build, emitted checked loop-index access, SIGABRT and the exact
scanner index diagnostic from both initial and minimized public replays. Omitted
mutation, failed-build and unrelated-stop synthetic classifier controls explicitly
produce no tail claim; they are harness tests, not native mutation runs. Guard pages,
ASan and optimized executable inspection belong to the separate parent trial.

Minimization preserves the failure class, fixed probe start and parser reference
acceptance. It establishes single-byte-deletion minimality only. Long initial
shared-error and harmless cases are retained as well as short minima. Checked C
selection is recorded by the presence of the checker-produced `loop_find`; the
bad block records the actual `differs` diagnostic and absence of that loop. A
rejected block's correct fallback is not evidence for the rejected optimization.
The shared-error case demonstrates why block equivalence and proof closure cannot
repair a common error in the specification and scalar code.
