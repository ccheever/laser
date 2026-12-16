## For the lead

No schema changes requested. Keep CLI_MAX_DIAGNOSTICS in render/cap.lsrk.
Provide cli_compile_path_warned_in, cli_compile_file_once, the warned
and inline variants and cli_compile_publication from analysis. The
driver needs ordered diagnostics even if a call also returned warnings.
