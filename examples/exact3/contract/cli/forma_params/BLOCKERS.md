# Forma parameter blockers

## Dependencies by source file

* forma_levels.rs consumes parsed app and package designs. The group
  has a K reader over a typed packet, but graph has no implementation
  in this checkout. A live generation of designs, tokens, roles and
  identities with the same lifetime as the graph is missing. The Rust
  parse provider and packet storage remain. The K reader scans in
  declaration order instead of retaining the Rust Names caches.
* forma_params.rs needs the source loader's complete and failed views,
  loaded package roots, component anatomy and library, normalized
  parameter and checked folding data, the editing provider and the
  mapped compile operation. K requests these operations, controls
  recovery, and projects the implemented parameter data. The host still
  assembles the IR and retains the revision. See the parent NEEDS.md
  entries for File, Checked, Design and Folding and Plan lowering.
* forma_uses.rs depends on that same graph plus the mapped plan with
  admitted style rows, source digests, element expressions, chains and
  state parts. The locations group has partial style and map projections.
  Its current interface cannot supply this whole view. Rust still
  admits styles, walks the syntax and nested JSON, and supplies files,
  manifests and the source map. The lane cannot change those producers.

The five test rows outside forma_levels each have at least one test
that exercises the compiler, formatter or other tools without entering
a replaced operation. Their empty traces are retained. Running an
extra unrelated operation would not demonstrate replay.

## Integration

Stock cargo test --offline --locked --no-fail-fast -p contract
-p exact-agent-mcp -- --test-threads=2 exited 101 twice. Each stock
run had 117 named failures and a stack abort. Examples from the logs
include “assertion `left == right` failed” in plain_plans_keep_their_wire_image,
“the omission records differ” in the ported suite, and
“unrepresented style alternative for style.background_image”.
The it binary printed “has overflowed its stack”. Replaying unreported
cases isolated stack_depth::deep_whens_fit_a_small_stack (exit -6).

The first adapter run also failed compile_cost on apps/notes/app.contract.
Its message was “34761928 instructions exceed 33762858; reduce compile work”.
The isolated repeats failed twice and passed once without entering K.
The last paired comparison is reported separately. The complete names,
Cargo exits, recovery counts and first error lines are in the group's
oracle/integration.json. The lane scratch directory retains the full
stock, adapted and recovered logs under target/fp.

## Friction

On 3214567e an integer match used for the byte escape table

    fn tag(c: u8) -> u32:
        match c:
            8: return 1
            _: return 0

elicited “handle each variant explicitly with Type.Variant: or Type.Variant(name):”.
The JSON writer uses an if chain. Integer match arms would make the
wire and escape tables shorter.

For the revision table corresponding to params_of_in, this export shape

    pub fn cli_params_of_in(edit entries: Arena[u32]) -> u32:
        return entries.len

produces “error: cases.cli_params_of_in: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.”
Keep the editable arena entry private to the join and expose a scalar
completion decision. A distinction between public K-only functions
and ABI exports would help.

In the loop over a parameter's alternative values, the initial form

    for i in 0..<size:
        var kept: Arena[u32]=arena_new(0)
        if not cli_fp_scan(b:,id: value,edit seen: kept): return -2

within the pinning walk triggered “[LSR1005] cannot consume outer moved value inside a loop body”.
The implementation now allocates the queue before the loop and calls
kept.clear() each time. Reusing the allocation is helpful, though a
fresh scoped arena per branch should also be expressible.

In the final comparison the adapted suite again added compile_cost.
Its message was “34707512 instructions exceed 33762858; reduce compile work”.
Three isolated reruns also exceeded the ceiling without any recorded K
entry. The failure is reproducible with this linked binary. Its cause
is unresolved. See oracle/cost.json. The group has no authority to
change the compiler or the test budget.
