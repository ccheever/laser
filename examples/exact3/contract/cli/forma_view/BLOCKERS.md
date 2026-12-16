# Forma view integration

The forma_params group has only a ledger. The Rust app index still provides
loading, levels, compilation and use sites. The source group is
private to the Contract binary. Five assigned suites exercise compiler or
export paths that never call the four view modules.

## Friction

The release artifacts use panic=abort. The first standalone rustc link
reported "the crate serde_json requires panic strategy abort which is
incompatible with this crate's strategy of unwind". The harness now passes
-Cpanic=abort. No compiler change is needed.

### Joining style and base

With the unchanged module from kernel/style/shared/vendor.py scale and
base 007 in the same directory, a K root importing base_digits from
number.lsrk and ks_scale_lookup from scale.lsrk fails with
`scale.lsrk: K line 432: shared type `base_Decimal` conflicts with a declaration in fields.lsrk`.
Both modules include the base number layouts. I wanted to import both
providers as published. The staging script scopes style's two embedded
number record names in scratch. Both vendored sources stay unchanged.

The scale module also reexports base_compare, base_scalar and base_validate.
The next build failed with `[LSR0203] duplicate native export 'base_compare', also defined by text.lsrk`.
The same scratch-only scoping now covers those three functions.

### Arena in a column loop

For the loop over shadow columns in forma_base.rs, placing the local
arena in the per-column loop failed at the loop head with
`view.lsrk: K line 1298: [LSR1005] cannot consume outer moved value inside a loop body`.
The shape was a loop over four columns with
`var folded: Arena[u32]=arena_new(0)` and `folded.push(bits)`
inside. I wanted a fresh arena dropped at each loop exit. I keep one
arena outside the loop and save the starting index for each column.

### Lending the initialized trace rows

The compiler rejects [the arena loan](repro/arena_view.lsrk) with
`[LSR0107] unknown Arena method as_slice`. Run
`laser test repro/arena_view.lsrk --json`. I wanted to pass a local
record arena's initialized prefix to a reader taking Slice[ViewRow].
A borrowed Arena[CliFvTrace] and an index precondition work across
the two modules. This issue holds back zero rows.

## Remaining capabilities

The four files below are still partial. The weights are whole assigned
rows held below complete, including code already ported. These small
passing tests isolate the required data or demonstrate the size
limit using arithmetic. They describe integration requirements.

| Source | Lines held | First missing capability | Minimal example |
|---|---:|---|---|
| forma_base.rs | 719 | Read both scheme values and their presentation from the server's pinned fold for one token and tuple. | [scheme](repro/forma_base.lsrk) |
| forma_packages.rs | 531 | Drive a confined directory walk from ordered host outcomes, including canonicalization, symlinks and listing failures. | [failed read](repro/forma_packages.lsrk) |
| forma_explain.rs | 291 | Look up mapped use sites on the lowered plan for this snapshot. | [site](repro/forma_explain.lsrk) |
| forma_answers.rs | 56 | Stream a large answer or input across multiple loans. The current single directory can exceed u32 even when the message alone fits. | [capacity](repro/forma_answers.lsrk) |

Run `laser test repro/forma_NAME.lsrk --json` on each. The four examples
each passed once. See NOTES.md for the requested interfaces. The style
provider also bounds expressions to 32 terms and levels. The current
writer needs its whole loan to fit in u32, and Rust still constructs
typed values from JSON. These limits preclude a complete source claim.

## Tests and integration

The reference exits 101 and a small-stack worker aborts. The
assigned forma_var case at line 149 expects a hint absent in the stock
diagnostic. The compiler and export cases now run the K design parser
or the K scale lookup. They do not establish that the CLI server
produced the result. The dependent exact-agent-mcp consumes the
library and cannot establish coverage for a binary-private module.
