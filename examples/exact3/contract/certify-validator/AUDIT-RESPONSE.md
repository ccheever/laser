# Audit response for contract/certify-validator

Commit ec4429be captured the Rust answers before the K fixes. The earlier implementation disagreed on 15 decoder cases.

## Validator findings

| Finding | Change | Regression check |
|---|---|---|
| C1 | Keep signed integer syntax through conversion and write negative zero as 0. | Raw MulConst and LinearIneq term and rhs inputs in `oracle/cases.py`. |
| C2 | Resolve positional fields in declaration order. Check length even for optional positions. | Sequence VarDomain, LinearIneq, SafeArithCheck, Certificate and FrameOnlyWrites plus short and long cases. |
| C3 | Resolve null-valued Add and Sub objects to their unit names before writing and calculating. | Wire and SafeArith calls for both spellings and malformed payloads. |
| C4 | Preserve syntactically valid lone escapes in skipped values while refusing them as typed strings. | Unknown field, nested unknown array and a required name containing a lone surrogate. |
| C5 | A root takes precedence over a wire key. | Cases include an additional value, a large exponent, a lone escape and a duplicate key inside the ignored wire field. |
| C6 | Count open containers at decode time. Give the typed adapter its own entry to the same validator. | 60–64 nested SafeArith nodes include the 61/62 boundary. The native driver separately validates a 70-level typed value. |
| C7 | Extend the stock corpus and exercise invalid bytes in private tests. | The twelve named faults are in `oracle/seeds.json`. |
| K4 | Read the payload with a checked map lookup in the Rust oracle. | A VarDomain request without value now yields rejection on both sides. |

The five projection cases exercise negative floor division, choosing the larger lower bound, a contradictory interval, a zero coefficient and the minimum i128 coefficient. A reflexive equality with no edges, duplicate rhs, version 2^32, and escaped control bytes cover four more mutations. `test_cv_tokens` checks the leading-zero rejection in the Base scanner. `test_cv_syntax` covers the ED A0 and E0 9F invalid UTF-8 ranges. The first equality seed accidentally modified the candidate branch where i was out of scope. The corrected seed matches the goal return only. Build errors abort the check.

Additional raw requests exposed four differences in the transport map. K now keeps the last wire and value keys, rejects undecodable outer names, and checks that the borrowed type name is unescaped. Vectors 278–283 also distinguish escaped enum keys and escaped names inside an ignored object.

The [reader notes](README.md#text-and-typed-certificates) explain the Base 004 selection and the 64-bit reference width. The Rust crate has no tests. The dependent exercises the K replacement for validate through three tests.

## Round 2

| Finding | Change and regression check |
|---|---|
| G1 | Vector 284 decodes a positional VarDomain with finite true and integral false. Reading both flags from slot 2 loses the first flag. |
| G2 | Vector 285 rejects a boolean payload for Add. Only null is accepted in this map form. |
| G3 | Vectors 286 and 287 wrap FrameOnlyWrites in 62 and 63 SafeArith nodes. Rust accepts the first and refuses the second. Lowering the envelope limit to 128 rejects the first. |
| M1 | The Rust driver's `typed` command saves the 70-level certificate and the result of `validate(&cert)` in `typed.jsonl`. It checks the return length before slicing. For each seed, `mutations.py` calls the adapter entry `cv_value` on this pair before testing text requests. The `typed depth` seed imposes the text limit only there. |

## Reproduction and mutation checks

- **K1** — `check.sh` takes the reference checkout and tools from the [environment](README.md#reproduction). The manifest with the reference path is created only in the build tree. No source generation from Rust is needed to compile K.
- **K2** — Every named seed runs against the native vector comparison. Any survivor must also pass the full three-arm suite, including private K tests. The leading-zero seed reaches that second check. Results are in `mutation-results.log` in the build directory.
- **K3** — The replay and mutation readers split JSONL as bytes. A vector puts U+2028 and U+0085 inside one answer.

The initial kmutate sweep covered 8 implementation files, including declarations. Of 280 seeded changes, 264 were refused after replaying survivors and timeouts with expanded tests, 7 timed out again and 9 were equivalent. [Sweep results](oracle/mutation-sweep.tsv) retain the original locations. A difference number is a zero-based vector index. [Equivalent changes](mutation-survivors.tsv) give the reason for each remaining survivor.

The [follow-up table](oracle/mutation-followup.tsv) shows two additional sets of 40 faults each in the JSON tree, validator and selected Base 004 helpers. The earlier set predates the outer map fix. The later set covers that fix. These are 240 trials, including repeats. After replay, 235 were refused, three timed out and the same equivalent escape assignment survived twice. The original root failure timeout now fails test_cv_nested_types. For repeated timeouts the witness gives the last test or vector entered. No timeout counts as a refusal.

The additional checks cover a nonmatching inequality, queue insertion without an incident edge, refusal status independent of the text, and workspace too small for the three regions after decoding. The parser tests include the zero parent sentinel, the UTF-8 boundary at U+0800 and a colon in an array. One attempted Base sweep stopped at the unchanged-copy check while new failing request vectors were in place. The completed runs started after the request fix.

Run the following from the crate directory for each module in the `files` list in `oracle/check.py`. The probe builds the copied source with Lean and forced checks, runs the private tests and compares output bytes, refusals and short-buffer behavior to committed vectors. It writes build files only in the disposable copy used by kmutate.

```bash
kmutate "$module.lsrk" --root . --jobs 1 --timeout 18 --run 'python3 oracle/probe.py' --out "$CARGO_TARGET_DIR/$module.tsv"
```


For the Base sweep, use a disposable copy of this crate. The following commands materialize the exact selected functions and direct the probe to the mutation copy. The vendored snapshot stays unchanged.

```bash
python3 - <<'PYTHON'
from pathlib import Path
from runpy import run_path
Path('base004.lsrk').write_text(run_path('oracle/base.py')['reader'](Path.cwd()))
probe = Path('oracle/probe.py')
probe.write_text(probe.read_text().replace('reader(Path.cwd())', "Path('base004.lsrk').read_text()"))
PYTHON
kmutate base004.lsrk --root . --jobs 1 --timeout 18 --run 'python3 oracle/probe.py' --out "$CARGO_TARGET_DIR/base004.tsv"
```
