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
