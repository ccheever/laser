# Forma conversion
## Friction

A Rust module in the binary cannot be imported through the contract library.
The harness must compile in a scratch workspace for private CLI comparisons.

### Arena lifetime inside counted loop

K for the three passes in forma_gen.rs admitted:

```
pub fn cli_fe_example() -> bool:
	for i in 0..<3:
		var ends: Arena[u32]=arena_new(0)
		if not ends.push(i): return false
	return true
```

The original loop produced [LSR1005] Error line 431:2 (15030..15048): cannot consume outer moved value inside a loop body.
I wanted ordinary lexical release on each iteration. Passing the mode
to cli_fe_pass gives each arena a function lifetime instead.
The reduction above reproduces with the current pin:
```
[LSR1005] Error line 2:2 (34..49): cannot consume outer moved value inside a loop body
```

## Integration and missing providers

After merging port/exact3 at 7ed7c602a the CLI driver, Forma design
lookup/server and params of an app have no K entry points in their
coverage tables. The Forma export and DTCG tables still have no K
implementations of dtcg, reimport_against, or pen::import_with.
The trial adapter can pass token and operation views and individual
results. It cannot transfer an owned graph through those absent calls.
The lead owns changes to the effect protocol. The four private command
modules are also absent from the public library interface of contract.

The control suite on the unmodified Exact3 pin fails in compile_cost,
it, llp1248_wave1, pages, ported, and vnext. The it process aborts
during stack_depth. The grouped icon row fails even with only that
test selected. Its expected source is Some("symbol:sf/bubble.left").
The actual value is Some("symbol:icon|bubble.left|0 -960 960 960|M760-200v-160H200Z|icons/reply.svg").
No CLI conversion is called in that case.

## File disposition after the second merge

Rechecked on integration b6a8643bd and compiler 335a4d45. The reduced
arena example still fails exactly as above. It has a K workaround and
does not hold up the port. No CLI LEAD-NOTES.md was present.

| Rust file | Missing contract or provider |
|---|---|
| src/forma_export.rs | Forma export.rs and reimport.rs are rung 0. The CLI needs the checked design to export, extract its digest and commit a baseline before publishing the requested output. File completions must cover the error and cleanup order. |
| src/forma_gen.rs | forma_params and forma_server are rung 0. No approved K handoff for the app's checked folding, export visibility, resolved vocabulary or parameter overlay. |
| src/forma_import.rs | The DTCG and pen implementations, export recognition and isolated planner transport are unavailable. The private packet cannot stand in for the pinned design, JSON request and Import result. |
| src/forma_import_css.rs | The driver and design overlay paths are rung 0. The retry loop needs ordered compiler diagnostics with line identities after each proposed edit. The CSS declaration parser and cascade also remain Rust. |
| tests/it/forma_gen.rs | Two cases use the sibling types command. A passing Rust CLI run cannot establish those inputs ran through the generation port. |
| tests/it/forma_icons.rs | These test compilation, layout and evaluation, with no call into these four modules. The grouped row also fails on the control. |
| tests/it/forma_motion.rs | Compilation, edits and use discovery route outside these four modules. No group implementation to replay for these cases. |

The golden fixture is replayed. NOTES.md lists the requested handoffs.
The test runner would need a passing stock suite to demonstrate integrated
replacement even after these dependencies arrive.
