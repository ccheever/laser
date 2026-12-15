# Contract emit

## Friction

The reach and type walks translated Rust recursion into loops over
type rows. A dynamic loop counting open type constructors failed the
Lean gate on 9d7587d8. Hoisting the count, using counted iteration and
splitting leaf emission from closing delimiters fixed it. I wanted to
write a single bounded walk with an early return and use the final
depth for the closing loop. The first joined build reported

    Lean certify gate failed on `all` (548 residual site(s)): cli_emit_valid (function 40) failed Lean cutpoint check, cli_emit_reach (function 50) failed Lean cutpoint check, cli_emit_rtype (function 51) failed Lean cutpoint check, cli_emit_struct (function 55) failed Lean cutpoint check, cli_emit_sources (function 56) failed Lean cutpoint check, cli_emit_rust (function 59) failed Lean cutpoint check, cli_rust_with_options (function 60) failed Lean cutpoint check, cli_rust (function 61) failed Lean cutpoint check, cli_rust_json (function 62) failed Lean cutpoint check

A reduced loop over only one read passed, so this is a report about
the larger loop shape. The failure disappeared in the smaller example.

### JSON index loan

For src/typescript.rs language_model_tools, base_json needs a mutable
slice of u32, one slot per input byte. I wanted to lend the initialized
portion of a local word arena as with bytes. This probe under
laser build probe.lsrk --release --lean --static-lib libprobe.a prints the following diagnostic.

    [LSR0107] unknown Arena method `as_mut_slice`

The caller lends tape storage. K owns traversal, bounds and all JSON decisions.

```beam
fn cli_emit_probe(edit a: Slice[u32]) -> u32:
	return a.len

@export_abi
pub fn cli_emit_trial(n: u32) -> u32:
	facets fuel
	var a: Arena[u32]=arena_new(0)
	for i in 0..<n:
		if not a.push(0): return 0
	return cli_emit_probe(edit a: a.as_mut_slice())
```

The comparison of two generated identifiers needs a scope to end the
write loan before reading the same arena. I used the following form.

    if true:
        let buf=scratch.as_mut_slice()
        first=cli_emit_ident(s: left, field:, edit dst: buf)
        second=cli_emit_ident(s: right, field:, edit dst: buf.tail_mut(as_u32(first)))
    let keys=scratch.as_slice()

I wanted the loan to end at the final use of buf without the conditional.
The example elides the two negative length checks. The current code has
both checks. This scope also explains the identity mutant at reach.lsrk
line 14. Shared record imports work for the options. Slice and arena
operations on the writable writer and its private rows still share a join.

## Integration blockers

* Stock Cargo aborted the it target with "fatal runtime error: stack
  overflow, aborting". With opt-level 1 for contract, contract-syntax,
  contract-analyze and contract-lower on both arms, the stock run finishes
  with 116 failures across compile_cost, it, llp1248_wave1, pages, ported
  and vnext. One stock failure reports "49547970 instructions exceed
  33762858". Others include "regions.container" and "unrepresented style
  alternative for style.border_radius_top_left". See evidence.json for
  the full named comparison. These tests are outside the six paths.
* The driver, graph, command, analysis and symbols groups have no joined
  production path here. The module adapter can supply record query 4,
  but the standalone build calls the stock module provider. The driver
  and graph must supply their own completions to replace source reads,
  loading and compilation. The design operation needs a path and a
  parsed Forma document. The editor's generic type table still consumes
  the private Rust inline, record, string union and key helpers.
* The Exact Plan projection has no full-plan validation or action-code
  alias resolver. The adapter supplies Plan::redecode, the Debug text
  on refusal and Plan::read_code. Replacing these requires a joined plan
  lease. A malformed-plan vector covers the resulting message only.
* The three typescript_refusals.rs cases call the compiler or runner
  without a writer. Two typescript.rs cases test static documentation
  and diagnostic traversal. Two others launch the command. Only the
  eight direct TypeScript cases have isolated writer replays.
* The integrated timings regress on all three measured workloads. Rust
  stays in place. The directive excluding reviewers leaves all three
  panel seats open. This lane claims no independent review.
