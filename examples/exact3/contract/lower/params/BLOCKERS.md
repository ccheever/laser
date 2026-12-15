# Contract lower · params

## Friction

The joined module normalizes two-space indentation. Earlier record import
restrictions are historical. Update 3 supports record calls and imports.
The group retains the lead's specified single module for its portable build.

### Editable comma groups on 378c10b8

For the two output buffers of params/rewrite.rs unused, the joined test
used this signature and passed both arguments with edit.

    pub fn cl_params_unused(defaults, reads: Slice[u8], edit marks, unused: Slice[u32]) -> u32:
      unused[0]=0
      return 1

    [LSR1003] cannot `.set(...)` on read-only `in Slice`
    [LSR0107] parameter mode mismatch for `unused` of `cl_params_unused`: passed `InOut`, expected `In`

I expected edit to apply to the comma group. Repeating the mode and type
for each output works. This also invalidated one kmutate baseline taken
while the declaration was changing. Repeat on the stable source.

### Quotient loop ends on 378c10b8

The loops for first design lines in params.rs and distinct expanded
values in scale.rs scan four-word and two-word rows. I wrote
`for i in 0..<n/2:` to visit prior rows. I want that form to verify.
The accepted spelling binds `let count=n/2` before `for i in 0..<count:`.
This is the quotient case of workaround 11. There is no Rust fallback.

Run `"$LASER" verify quotient.lsrk --lean` with this file.

```
pub fn cl_params_probe(n: u32) -> u32:
  facets no_gc, fuel
  var result: u32=0
  for i in 0..<n/2:
    result=result+1
  return result
```

```
verify quotient.lsrk: RESIDUALS (33.38 ms)
  Tier-1 verified 0/1 fns, score=-0.100
  quotient.cl_params_probe (function 0), declared on K line 1: Lean cutpoint check failed. Function not proved.
  Tier-1 fn cl_params_probe: 1/2 checks deleted, 0 farkas certs, 1 residuals
  LEAN CERTIFY_FAILED (32.85 ms, 0/2 sites Lean-certified, fail-closed mask applied)
    [LEAN_CUTPOINT_FAIL] cl_params_probe (line 1:1 (0..38)) [fn_cutpoint]: Lean Checker rejected function `cl_params_probe` cutpoints or acyclicity check (entire function mask revoked fail-closed)
      hint: Check loop `invariant` clauses (must hold at entry, back-edge, and continue) and ensure call graph is acyclic.
    [LEAN_CUTPOINT_FAIL] cl_params_probe (line 4:3 (82..99)) site #0 [div_zero]: site #0 (div_zero) revoked because a loop/branch cutpoint in `cl_params_probe` failed
      hint: Strengthen the enclosing loop `invariant` so entry and back-edge Farkas certificates succeed.
    [LEAN_CERT_MISSING] cl_params_probe (line 5:5 (104..119)) site #1 [arith_overflow]: cannot prove `result <= 4294967294` from cutpoint facts: n >= 0, i >= 0, result >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `result <= 4294967294`.
```

## Remaining work on Update 4

These are integration dependencies. No new compiler rejection was found.
Each file in repro/ is a minimal test to append to the joined K library.
Each isolates an input that the rest of the port still needs to produce
or publish. A supplied completion or token list is a fixture. No K test
here claims to compute the missing input. To run from this directory,
with the lane environment sourced, use

```sh
python3 -B oracle/join.py > "$LANE_ROOT/scratch/repro5.lsrk"
cat repro/*.lsrk >> "$LANE_ROOT/scratch/repro5.lsrk"
cd "$LANE_ROOT/scratch"
"$LASER" test repro5.lsrk
```

Observed output on the joined examples

```
3-arm parity test repro5.lsrk: 5/5 passed (Native -O3 == ASan/UBSan == Pilot) in 6392.65 ms
```

Counts below use inclusive physical ranges at the Exact3 pin, including
comments and blanks inside the spans. They measure source regions still
requiring the capability, including partially replaced functions. They
are estimates of the affected share and give no replacement credit for
other lines. Denominators include the original tests.

| Assigned file | One missing capability | Affected ranges | Lines | Share | Reproducer |
|---|---|---|---:|---:|---|
| params.rs | Rebuild a checked Forma design with component aliases and override probes | 95–165, 232–234, 422–756 | 409/1043 | 39.2% | repro/params.lsrk |
| params/rewrite.rs | Edit and recheck a component view while retaining source and expansion ownership | 24–34, 66–108, 245–544, 564–643, 660–873 | 648/950 | 68.2% | repro/rewrite.lsrk |
| motion.rs | Produce and apply the merged application's checked timing tokens to a view | 65–72, 77–152, 221–278, 282–298, 302–310, 325–336, 342–423 | 262/506 | 51.8% | repro/motion.lsrk |
| scale.rs | Evaluate and validate per-column kernel length and shadow expressions | 45–54, 64–73, 80–93, 101–125, 129–139, 149–164 | 86/209 | 41.1% | repro/scale.lsrk |
| var_tokens.rs | Recover the original literals of an expanded checked file for carried rows | 47–124, 145–407, 431–581, 886–913 | 520/1013 | 51.3% | repro/var_tokens.lsrk |

### params.rs

The repro accepts a range and identifies the file being edited. An alias
may be inside the range for one checked tuple and outside for another.
The declaration does not contain either value. Forma now has K
implementations for parameter lookup, the token stack, value folding and
IR serialization. The lead assembly does not yet supply
the checked design and per-override folding, including icons, needed by
folded_in. Rust still provides design parsing, layout and fold probes.
The K adapter uses an indexed display table, original ordinals and a
borrowed owner spelling.

### params/rewrite.rs

The same symbol string is an image source in one location and text
content in another. The whole-word scan cannot infer that location, the
owning component, or the propagation of a rewritten argument. The syntax
tree store and member lookup have landed. The syntax walk and span
editors now support staged edits. The span editor still requires visitor
replies. Lowering components.rs and cx.rs do not supply the expanded view
and publication path to this group. Rust still visits the actual view,
extracts classes and calls the scoped naming function. K groups owners,
selects sources, rewrites literals, scans expanded words and follows
default references.

### motion.rs

The same motion word produces a replacement only after a duration or
easing token successfully folds. A row name and raw design text do not
carry that result. Lowering theme/packages.rs and theme.rs must merge app
and package designs, select the theme and expose the checked folding to
this pass. The standalone Forma token stack cannot determine that merged
application context. K computes fold policy and site order, including
helper strings and quoted holes. Rust orchestrates the file walk, calls Forma, reenters
nested expressions and attaches spans to published sites.

### scale.rs

Both expressions in the repro pass the base-name admission test. The
product of two lengths fails dimensional evaluation. Kernel style now
covers numeric prefixes, equal-unit merges and child ordering. Its
partial calc/parse.rs and calc/simplify.rs still use Rust for expression
parsing and product folds. Kernel effects/paint.lsrk implements shadow
grammar, refusal order, CSS and wire layout. It still depends on Rust
for color resolution and link state. The group lacks a complete kernel
fold and linked validator. K substitutes each column, splits shadow
expressions, reconstructs the text from replies and selects the first
failure. Rust calls scale::fold and BoxShadows::check or TextShadow::check.
It owns the declaration list, column iteration and by_column projection.

### var_tokens.rs

The same literal is unknown in one design and present in another. Even
with resolved names, an identical source literal and an argument carried
across expansion have different owners. The spelling alone does not
select a rewrite. The available syntax span editor stages location
changes. Reconstructing original literal ownership needs the matching
pre-expansion file and lazy cache in lowering components.rs and cx.rs.
Rust supplies checked role and kind candidates and mutates rows. K
extracts call names, selects admissible declarations, formats refusals and reconstructs
accepted completed templates.
