# Forma parameter blockers

## Provider needed for each source file

The counts in the second column are the complete file sizes held at rung
2. The third column is a narrower measure of overlap. It counts original
source lines still present verbatim in the rendered module, including
signatures, comments and blank lines. It excludes new adapter code. It
does not estimate how many lines a compiler improvement would eliminate.

| Rust file | Lines at rung 2 | Unchanged lines | Missing capability |
|---|---:|---:|---|
| forma_uses.rs | 930 | 411 | One live mapped plan with syntax operands, admitted StyleId bindings, paths and source locations from the same graph |
| forma_params.rs | 711 | 353 | A checked editable app generation with a load, fold, mapped recompile and publication result for the same revision |
| forma_levels.rs | 417 | 86 | A reusable generation of parsed app and package designs with tokens, identities and roles |

The graph, syntax, lowering, locations and Forma groups own the needed producers. See the parent NEEDS.md and
the group NOTES.md. The three small examples in repro/ demonstrate
constraints on handoff to the host on 3214567e. None of the three
diagnostics by itself proves that the corresponding provider cannot
be implemented. The current K code works around each of them.

* For forma_uses run `laser check repro/forma_uses.lsrk`. The result
  is `LSR0107` on line 9, “unknown method `take` for this receiver”.
  The same origin query on the complete typed slice builds for native
  and Wasm. The visitor uses complete slices, with separately sized
  test arrays. A typed subslice would allow a provider to lend the
  active prefix without copying. Path canonicalization, manifest I/O,
  decoding serde_json::Value, syntax access and style admission remain
  in Rust.
* For forma_params run the Wasm build below. Its result is `LSR0105`,
  “function parameters require a private function. Export a wrapper
  with a concrete target”. The adapter supplies synchronous provider
  completions. File reads and writes, the checked overlay, loading and
  folding, CSS values, and component IR assembly remain in Rust.
  A joined K provider could take the private call directly.
* The forma_levels build rejects the retained design arena with
  “Wasm Arena, Pool and Handle values must stay inside a call”.
  A packet and per-walk name table avoid exposing an arena in the ABI.
  Rust still parses and owns the documents and applies JSON results.
  The public OnceCell fields stay empty. Private name maps are gone.

From the group directory with the lane environment loaded, run these
two negative builds separately. Both exited 1.

```sh
"$LASER" build repro/forma_params.lsrk --target=wasm32 --release -o "$CARGO_TARGET_DIR/fp/params-repro.wasm"
"$LASER" build repro/forma_levels.lsrk --target=wasm32 --release -o "$CARGO_TARGET_DIR/fp/levels-repro.wasm"
```

The overlap counts use difflib.SequenceMatcher on splitlines() with
autojunk disabled, original first and rendered second, summing the
sizes of matching blocks. The private packets assume trusted structural
offsets and total size within the u32 ABI. Larger aggregated inputs and
allocation failure have no equivalence claim. The generated suite tests
no floating-point API. It puts raw IEEE edge patterns in bytecode operands.


## Host handoff examples

The Expr::walk loan in forma_uses.rs carries all children. A compact
mapped plan would lend just the active Binding range. The equivalent
Rust loan is &rows[..=index]. For the editing operation the Rust
check_with closure in forma_params.rs takes the modified text and
checks it under the current compile context. Its completion is modeled
as a boolean in the example. In forma_levels.rs Designs::read retains
parsed packages for later Designs::walk calls. The arena example reduces
that lifetime to a second query of the same design.

Observed diagnostics on compiler 3214567e follow. Time-dependent check
headers are omitted.

repro/forma_uses.lsrk exited 1.

```text
  [LSR0107] Error line 9:2 (213..242): unknown method `take` for this receiver
  [LSR0107] Error line 10:2 (244..271): unknown method `at` for this receiver
```

repro/forma_params.lsrk exited 1.

```text
[LSR0105] function parameters require a private function. Export a wrapper with a concrete target
```

repro/forma_levels.lsrk exited 1.

```text
error: forma_levels.lines: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
```

## Integration

Stock cargo test --offline --locked --no-fail-fast -p contract
-p exact-agent-mcp -- --test-threads=2 exited 101. All comparisons have a stack abort. The named
failure counts vary. See REPORT.md for the paired counts. Examples from the logs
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

The pre-refresh comparison added compile_cost.
Its message was “34707512 instructions exceed 33762858; reduce compile work”.
Three isolated reruns also exceeded the ceiling without any recorded K
entry. The failure is reproducible with this linked binary. Its cause
is unresolved. See oracle/cost.json. The test budget and compiler are unchanged.


The refreshed scope check also added compile_cost. The error on the
adapted build was “34361342 instructions exceed 33762858”. A traced
rerun of its Notes app measured 34,025,145 with no completed K binding.
Other runs failed this gate on both builds or on stock alone. Keep the
gate and compare the complete named failure sets. The group cannot
claim rung 3 while either suite fails.

On 3214567e a single edit before a group of slice arguments grants
mutation to the first one only. Repeating edit on every output slice
removed LSR1003 and LSR0105 in diagnostic and projection. For example,
the accepted form is `edit a: Slice[u32], edit b: Slice[u32]`. The
shorter `edit a, b: Slice[u32]` would be useful for a row and its index.

## Final comparison after the refresh

Only the adapted build failed compile_cost in the final pair. The
Notes fixture reported “apps/notes/app.contract: 33814419 instructions
exceed 33762858; reduce compile work”. Three isolated runs of the same
adapted binary had minima of 33,831,146, 33,800,298 and 33,813,885.
None recorded a completed K binding. The cause is unresolved. See
oracle/cost.json for the measurements and oracle/integration.json for
both suites.
