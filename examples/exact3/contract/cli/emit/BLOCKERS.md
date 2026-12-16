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
portion of a local word arena as with bytes. The [probe](repro/word_tape.lsrk) under
`$LASER check repro/word_tape.lsrk` gives the diagnostic below.
This holds back 0 of 752 lines.

    [LSR0107] Error line 10:2 (203..250): unknown Arena method `as_mut_slice`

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

An earlier comparison of two normalized names borrowed one writable
arena twice. It needed an explicit scope before the following read.

    if true:
        let buf=scratch.as_mut_slice()
        first=cli_emit_ident(s: left, field:, edit dst: buf)
        second=cli_emit_ident(s: right, field:, edit dst: buf.tail_mut(as_u32(first)))
    let keys=scratch.as_slice()

I wanted the loan to end at the final use of buf. The new trie removes
the paired normalization and this workaround. The writer owns its
arenas and passes them between helpers. Update 7 still reports LSR0107
for the word-tape probe. The caller supplies that mutable slice.

## Test coverage

* **tests/it/typescript.rs** now runs the 21-line unknown-handler case
  through a K contract overlay and ordered batch. A K replay reads the
  declaration and reference text used by the 28-line docs test and checks
  all sixteen predicates. The two subprocess tests (lines 99–141 and
  299–341, 86 of 415 lines, 20.7%) reach the writer with the valid
  CONTRACT fixture. Invalid arguments, --check, build and publication
  still need the command group. See [the specific operations](NOTES.md).
  This keeps the test row partial even with all tests passing.
* **tests/it/typescript_refusals.rs** now exercises K dispatch in all
  three cases. The driver sequences the calls and stops at a refusal.
  Rust still parses and checks each expression, constructs the error
  and edit suggestion and lowers the Plan. The reversal case also boots
  a Rust runner and reads its view before and after clear. These parts
  span all three cases, so the 190-line row is partial at rung 1.

The driver landed during the second audit pass. Its cli_compile and
cli_compile_path_source_all construct requests from IDs. They do not
accept raw source bytes in place of the external compiler. The earlier
[standalone](repro/typescript.lsrk) [probes](repro/typescript_refusals.lsrk)
show why the emitter alone cannot provide that behavior. The active
[driver probe](oracle/driver_cases.py) now uses the published request
types and the original producer adapter. It verifies that skipping the
dispatch or replacing the returned stage fails all four selected tests.
See driver_probe in [the check](evidence.json).

## Integration

The isolated build implements each assigned writer and issues dependency
requests. The file, graph, module, compilation, Plan revalidation, Forma
parse and raw checked shapes and aliases come from their Rust owners.
K interprets both node forms, including aliased records, enum labels,
pending children and unsupported types. The shared ts_nodes module
covers the full callback.
Joining another group's K providers requires matching leases and request
handlers at the crate level. These are external calls from the assigned
files. See [NOTES.md](NOTES.md) for the interface.

An earlier stock it binary aborted with `fatal runtime error: stack
overflow, aborting`. Both current arms set test opt-level 1 for contract,
contract-syntax, contract-analyze and contract-lower with two test threads.
The original test sources, checks and thresholds stay in force.

The 116 common failures block all three source rows at rung 2. There
were 107 in it, four in vnext, two in ported and one each in compile_cost,
llp1248_wave1 and pages. Examples include the instruction budget for
apps/notes/app.contract, regions.container and the style representation
for border_radius_top_left. None of the failures is an assigned case.
Both arms kept all original assertions. These are Rust test failures
outside the emitter. There is no missing K syntax to reproduce here.
See [the paired suite logs](oracle/suite-output.txt.gz). Separate from
the correctness gate, the integrated Upload, TypeScript and checked
record comparisons are slower than Rust. The checked record took
3.55 times the Rust time with a paired 95% interval of 3.03–4.83.
Post bindings and the unknown-timer snapshot remain inconclusive.

## Shared driver build friction

At 3214567e the lead's imported arena functions and a custom Wasm stack
cannot be used together. In the former trial build the flag
`--wasm-ld-arg=-zstack-size=262144` produced the following message.

    error: Wasm arena loans between modules exclude custom shims and linker arguments

Without the flag, two replay frames reached 77,024 bytes against the
65,536 byte limit. I wanted a supported way to select the stack size
for the test harness. The replay uses laser test on all three builds.
The mutation command builds a native executable for the fixed tests.
The production Wasm exports fit the default and run in Node.
This costs no coverage lines.
