## For the lead

No schema changes requested. Keep CLI_MAX_DIAGNOSTICS in render/cap.lsrk.
Provide cli_compile_path_warned_in, cli_compile_file_once, the warned
and inline variants and cli_compile_publication from analysis. The
driver needs ordered diagnostics even if a call also returned warnings.

The shared compile call needs a distinct completion for Err(Vec::new()).
In shared/compile_call.lsrk add cli_compile_stopped(edit turn: CliCompileCall)
returning bool. Reject unless turn.stage == 11, otherwise set stage to 1
and errors to 0 and return true. This was observed in the Forma scrub
budget test. The local synchronous log uses stage 20 for that completion.

Build the driver through oracle/stage.py. Stage the shared compile
protocol once. Keep cli_compile_warnings private in a Wasm join and
expose the slice sorter. The bake plan, MIDI and activities readers
also occur once. The analysis, graph and session producers must keep
their handles valid through each reply. Full integration needs the
loaded graph, diagnostic and plan publication APIs plus callable
cli_boot and cli_compute_layout before the adapter can drop Rust objects.

The driver now imports CliDiagnosticBatch from shared/diagnostics.lsrk
and CliCompileError from shared.lsrk. Its local step.lsrk defines only
CliDriverStep, the borrowed tag, selector boundaries and optional method
end for an authored launch. It does not duplicate a syntax AST. Stage
step.lsrk alongside the driver join. A shared graph loader must return
the parsed file and source resolver together. Keep the resolver live
through collection admission and expansion so that a later error is
resolved against the same file. The snapshot call still needs the
checked-file lease accepted by cl_lower_all plus ordered lower warnings.
