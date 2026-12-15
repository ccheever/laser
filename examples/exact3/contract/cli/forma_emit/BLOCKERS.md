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

At integration commit b6a8643bd the CLI driver, Forma design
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

## Update 6 disposition

No compiler limitation blocks the conversion code below. These are
unavailable integration entry points at the last merge. Each probe names
one necessary provider. Line counts are the sizes of the rows held below
complete or replayed. They include work already running in K.

| File | Lines held | Required entry | Probe |
|---|---:|---|---|
| tests/it/forma_icons.rs | 1125 | cli_compile_path | repro/icons.lsrk |
| src/forma_gen.rs | 622 | cli_params_of | repro/gen.lsrk |
| src/forma_import_css.rs | 582 | cli_compile_session_check_path_source_with_overlays | repro/css.lsrk |
| src/forma_import.rs | 542 | forma_import_dtcg_import_with | repro/import.lsrk |
| src/forma_export.rs | 349 | forma_export_dtcg | repro/export.lsrk |
| tests/it/forma_motion.rs | 306 | cli_motion_sites | repro/motion.lsrk |

- tests/it/forma_icons.rs calls contract::compile_path and icon layout. The full app fixture needs a K compiler plan before the bake and icon assertions can observe K. The check and eval verbs also live outside this group.
- src/forma_gen.rs calls contract::forma_params::params_of. The projection needs the checked app and package parameters. Rust still supplies resolved non-colour values, app lookup, checking and filesystem calls.
- src/forma_import_css.rs calls admission_with_overlay. The retry loop needs a compiler result for each proposed design edit with original file and line identities.
- src/forma_import.rs calls dtcg::import_with. A plan cannot publish Import rows without the DTCG provider. Rust retains serde_json::Value, the isolated worker and importer calls.
- src/forma_export.rs calls exact_forma::export::dtcg. The generator consumes a checked folding. K has no provider for the DTCG payload or its design digest.
- tests/it/forma_motion.rs calls contract::forma_uses::motion_sites. The motion fixtures need the app parameter index and compiler. None calls this group’s conversion functions.

The staged adapter retains 177 original lines in forma_gen.rs, 314 in
forma_import_css.rs, 394 in forma_import.rs and 259 in forma_export.rs.
These are line matches against the pin with Python SequenceMatcher and
autojunk disabled. They include comments, braces, declarations, I/O and
in-file tests, so they cannot be attributed entirely to missing providers.
The two untouched fixtures retain all 1,125 and 306 lines respectively.

The arena example under repro still gets LSR1005. It blocks zero lines.
The command-level compiler and Forma APIs above are owned elsewhere.
No machine-dependent feature or language extension would provide their
semantics. The CLI lead has the required interfaces in NOTES.md.

### Friction on Update 6

The temporary declaration tables in forma_import_css.rs need a mutable
word slice at the existing Exchange interface. In repro/words.lsrk the
desired `let view=words.as_mut_slice()` on Arena[u32] produces

```
[LSR0107] Error line 4:2 (99..128): unknown Arena method `as_mut_slice`
```

A byte arena can supply its view. For words, the adapter lends four
initialized arrays and K fills and reads them. The two K files share
CliFeWinner directly, with borrowed arenas for the ordered rows and hash
slots. All source ordering and baseline heaps use indexed K arenas.
This is a storage cost and holds back zero lines.

The first combined tape reader failed the full Lean build with
`cli_fe_blocks (function 83) failed Lean cutpoint check, cli_fe_cascade
(function 84) failed Lean cutpoint check`. I wanted to consume the fields
inside the outer scan. Separating the field walk into cli_fe_offsets,
the table build into cli_fe_table and the retry into cli_fe_parse_sheet
kept all runtime guards and passed the gate.
