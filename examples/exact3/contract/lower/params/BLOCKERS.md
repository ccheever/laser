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

### Shared service fixtures on 335a4d45

Initial tests used `out` for a local, passed positional arguments to
imported functions and compared a shifted value inline. Diagnostics
included LSR0002, LSR0108 and LSR0010. I used a different local name,
explicit labels such as `generation: 0` and an intermediate value for
the shift. An incorrectly typed sentinel in the map fixture also
produced LSR0105. I wanted an unambiguous comparison directly on
the shift and an error at the local declaration for a reserved name.

### Live document fixtures on 3214567e

The first fixture filled five editable buffers without returning a
value. The helper declaration needed an explicit result. I used
`-> bool` and checked the result at each call. A clearer indication
at the declaration would have helped. No compiler change was needed.

### Linked kernel style on 3214567e

Importing the scale and shadows bundle in the lead's flat module
would redeclare 181 names, including base, schema, color and num
helpers. The separate consumer imports the provider unchanged. The
flat join uses the checked projection in oracle/style.py. Keeping
its helpers public leaked extra functions into the generated ABI.
The projection now hides those functions. A join preserving separate
module scopes and public record identity would avoid this second file.

### Arena visibility on 3214567e

The initial flattened test suite failed its Wasm build with

```
error: suite.forma_materialize: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
```

The shared functions need public visibility for separate imports.
In the flat module both forma_materialize and forma_probe_fold
are private. The caller keeps their arenas and exposes only slices.
This preserved the published files and all 171 Wasm tests passed.
A module export list independent of helper visibility would simplify
this join.

### Metadata loops and imports on 3214567e

The first cl_params_metadata carried the default rewrite, unknown-name
loop and attribute walk in one function. Lean could not certify the
loop cutpoint. I wanted to reuse the output cursor directly across
the loops. I moved the last walk into cl_params_metadata_attrs and
checked the row prefix at entry. Verification then finished. The
separate consumer also saw two base_Decimal definitions after adding
the CLI siblings. I wanted one shared fields module in both join
modes. oracle/join.py now stages the real module and omits its
placeholder from the consumer.

### Sibling operations on 3214567e

The shared modules import their own operations from token_ops,
rewrite_ops, timing_ops and scale_ops. The consumer also defines
the original public functions. Importing a second copy of the same
operation under its original name causes a collision. A small example
is cl_motion_is_row in both the consumer and the timing operations.
I wanted both consumers to refer to the single implementation. For
the isolated import test the staging step gives each operations
module private names and updates its imports. The production join
still contains the original definitions once.

An empty test input borrowed through slots.as_slice().take(0) and an
output through slots.as_mut_slice() in the same call produced LSR1003.
Even a zero-length loan retains its source. I used a separate empty
metadata buffer. Directly slicing a byte literal also needed an
intermediate binding. It would help to create an empty typed view
without separate storage.

## Remaining work on Update 7

These are integration dependencies. No new compiler rejection was found.
Each file in repro/ is a minimal test to append to the joined K library.
Each isolates an input that the rest of the port still needs to produce
or publish. A supplied completion or token list is a fixture. No K test
here claims to compute the missing input. To run from this directory,
with the lane environment sourced, use

```sh
python3 -B oracle/join.py > "$LANE_ROOT/scratch/repro6.lsrk"
cat repro/*.lsrk >> "$LANE_ROOT/scratch/repro6.lsrk"
cd "$LANE_ROOT/scratch"
"$LASER" test repro6.lsrk --json
```

Observed fields from the complete entry on 3214567e

```
"ok":true,"passed":5,"failed":0,"pilot_fuel":5000000,"fuel_exhausted":0,"arms":["native-o3","native-asan-ubsan","pilot"]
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
| scale.rs | Retain scale declarations and project typed by_column results | 12–14, 21–26, 149–164, 168–171, 187–190 | 33/209 | 15.8% | repro/scale.lsrk |
| var_tokens.rs | Provide role and kind information and publish the changed checked view | 47–124, 145–407, 431–581, 886–913 | 520/1013 | 51.3% | repro/var_tokens.lsrk |

### params.rs

The repro accepts a range and identifies the file being edited. An alias
may be inside the range for one checked tuple and outside for another.
The declaration does not contain either value. Forma now has K
implementations for parameter lookup, the token stack, value folding and
IR serialization. The lead assembly does not yet supply
the checked design and per-override folding, including icons, needed by
folded_in. Rust still provides design parsing, layout and fold probes.
K reads File and component rows, emits design and parameter order,
and selects the synthetic namespace and replacement tables, retaining
the original merged handle. K materializes parameter edits and dial
readers and uses the shared Folded buckets for checked token and
icon responses. The first override and the written span also come
from K. The binding and vocabulary input for forma_check_probe needs
conditions, axes, profiles and roles absent from this projection. For written ranges K now owns transitive reads, batch selection,
retry, filtering and diagnostic order. K also produces design token
defaults and metadata. The 409 lines include those partially migrated
bodies. Rust still parses DesignSource and projects payloads, calls
laid, stand_in_profiles and check_design per selected batch, and runs
folded_in to obtain the typed findings. The missing producer and field
list are in NOTES.md.

### params/rewrite.rs

The same symbol string is an image source in one location and text
content in another. The whole-word scan cannot infer that location, the
owning component, or the propagation of a rewritten argument. The syntax
tree store and member lookup have landed. The syntax walk and span
editors now support staged edits. The span editor still requires visitor
replies. Lowering components.rs and cx.rs do not supply the expanded view
and publication path to this group. Rust still visits the actual view,
extracts classes and projects the binder context. K now owns callback
ranges, scoped component naming, default and option edits and both
unknown and scope messages. K keeps original class declarations and raw attributes,
resolves first spans and sole owners, propagates expression context,
checks occurrence scopes and rewrites literals. It also classifies
source branches through the syntax index and commits proposed style
values against the original attribute occurrences. Source IDs are local
to a synchronous projection. The shared arenas give no access to
mutable checked syntax, callbacks or diagnostic publication.

### motion.rs

The same motion word produces a replacement only after a duration or
easing token successfully folds. K merges package rows, requests
the fold and reads timing ranges from the sealed first tuple.
The shared timing job emits edits for attribute literals and ordered
sites for both attributes and read-only arguments. Rust retains the
helper template walk, per-parent lists and final application. The
graphics owner has the Plan and keyframe triples.
Rust supplies the checker, projects nested expressions and publishes
spans. The shared result writer needs a producer over the actual
merged and laid-out design.

### scale.rs

K now calls ks_scale_evaluate, ks_shadow_link and ks_shadow_reason.
It handles implicit closing parentheses at EOF and preserves ordered
diagnostics. It validates platform references with ks_theme_color
and lends their fallback to the shadow reader. A registered profile
still needs the live registry. The repro exercises base-name hiding. Only the caller
knows which declarations are live. The shared scale batch now stores
the declarations and per-column values for a query. K handles distinct
expansion, location and refusal. LowerCx still stores the source Vec.
It cannot lend a retained declaration batch to this group. Rust still
drives the standalone column helpers. See NOTES.md for the individual
column results the batch needs to expose.

### var_tokens.rs

The same literal is unknown in one design and present in another. Even
with resolved names, an identical source literal and an argument carried
across expansion have different owners. The spelling alone does not
select a rewrite. The new path matches CtFileLease against the
authored root, expanded root and type loan. K traverses the projected
literal values, keeps initializer context, selects carried attributes
and fallback spans and commits accepted candidates. Rust projects
the element lists and spans, owns the lazy FileTokens buffers, supplies
the parsed design, checker and role validation and attaches rewritten rows to a Checked
clone. The checked service cannot publish that changed root or supply
those payloads. K now selects package contributions, bands their
locations and reads checked kinds from first-tuple records. Shared K
operations publish names, index first literal spans, derive candidate
kinds and commit whole attribute replacements. The callback still
needs the persistent file, type loan, roles and fallback span handles
to construct replacement expressions and update the checked root.

## Crate assembly

Resolved at 6af607bf61. The lead production_source now links the
collections Plan helpers and checks shared scale dependencies.
The release build with ABI emission passed on 724 inputs. Lean
certified 45,263 of 73,620 sites across three modules.

## WebAssembly result buffer

The initial clean run on 170bdc323c stopped at the document branch
fixture with this assertion in the Node runner.

```
AssertionError [ERR_ASSERTION]: laser_test_cl_params_document_branches
undefined !== 1
```

The runner created one Uint8Array before the first export. When an
export grew memory, the old view became detached. Reacquiring the
view after the call, at the same result offset, passed all 166 checks
on the same binary. The check still requires zero ABI status and a
result byte of one for each export. This was a harness bug.
