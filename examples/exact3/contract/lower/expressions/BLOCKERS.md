# Expressions

## Friction

The default Xcode 27.2 SDK fails to link even a standalone K boolean test
with the installed lld. The first full parity run reported
`ld64.lld: error: could not load TAPI file .../usr/lib/libm.tbd: malformed file`
and `unknown target arm64e.x1-macos`. Selecting the installed SDK 26 with
SDKROOT resolved this. The driver discovers it through pkgutil. No K change.
For the Rust oracle, linking only rlib directories loses procedural macros
(E0463). Use every artifact directory from Cargo JSON and -Cpanic=abort to
match the release profile.

The first Wasm test build reported `suite.cl_expressions_shape_check (function 87), declared on K line 2363: Lean cutpoint check failed. Function not proved. See loops on K lines 2373, 2377.`
The function unpacked three FixedArrays then looped through capacity and output
comparisons. Passing their slices to cl_expressions_shape_arrays instead kept
both loops intact and certified. Prefer keeping setup and comparison together.

The failing Wasm case is reproducible at the shape comparison boundary.
The original form kept the following loop in the function that filled
the three arrays, with expected IDs unpacked from the Rust vector.

```lsrk
  for i in 0..<n:
    if ids[i]!=expected.read_u32_le(i*4): return false
```

The passing version in oracle/replay.lsrk separates unpacking from
cl_expressions_shape_arrays. The arrays and comparisons still run on
each target. The diagnostic above came from the full joined suite.
I did not isolate it in a standalone reduced file. No compiler change
or unchecked build was needed.

## Interfaces still open

The group owns seven paths only. At the integrated checkout, run the
following in contract/lower to see which live callers are available.

```sh
for group in entry components attributes design; do
  test -d "$group" || echo "$group missing"
done
```

All four are absent. The Plan crate has builder functions. This checkout
does not yet join those functions to the same checked lowering job that
owns scopes, interning, origins, sharing and diagnostics. The group can
exercise a borrowed generation and a value or code consumer in isolation.
The following work remains for a full replacement.

| Rust path | First missing production boundary | Work retained by the adapter or not yet ported |
|---|---|---|
| src/expr.rs | Entry's typed lookup and builder, components/shared_expression, attributes/compile_path and design/theme | The complete syntax walk, inferred result types, templates, source and text calls, motion propagation, inferred ternary cache, and selection of extension calls. Closed evaluator bodies already use K. |
| src/static_data.rs | Entry's fallible ty_id, str, code and derive publication on one builder | The bridge projects Rust Ty fields and applies K operation pairs to Asm. It resolves record types after a successful K walk. On a malformed record, a simultaneous type failure may therefore lose precedence. A list beyond the projection's u32 range cannot be represented. |
| src/stmts.rs | Entry action and site publication plus origin write decisions and match_view arm lookup | Rust walks action syntax, manages the lexical name stack, writes and command sites, and supplies origin and native callbacks. Special payloads such as observe, game messages and activity descriptors still require the visitor. |
| src/tagged_enums.rs | attributes/match_view and entry type interning | The pattern classifier, condition and binding producers must issue ordered children. Rust retains type unification, recursive type projection and variant dispatch. A checked match frame alone cannot resolve an outcome. |
| src/asserts.rs | Entry construction and finish, shared function bodies and locale bake | Rust prepares the disposable Lowerer and typed input, handles effectful compiler services and finishes the temporary Plan. K selects pages and schedules replies, and assembles a closed expression subset. |

These are group integration and ownership gaps. None is a new K compiler
limitation. The unchecked remainder is excluded from the completion count.
