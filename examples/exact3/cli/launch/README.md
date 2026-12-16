# CLI launch

| Original | K interface | Host boundary |
|---|---|---|
| dev_preflight::main, tui::main, locate_agent_mcp, locate_tui_build | xcli_launch_step, xcli_delegate_text | Borrow words and the environment. Test one candidate at a time. Wait for the selected child. |
| session::main | xcli_session | Hold callbacks and a new session's join handle until the requested join. |
| static_web::parse, static_web::main | xcli_web_options, xcli_web_step | Lend argument bytes and a revision. Keep the foreign build outcome until emission. |
| main, parts, refused | xcli_entry, xcli_parts | Lend OS words. Resolve requested environment, file and toolchain effects. |

The binary borrows the CLI library's generated bindings. Session and
delegation each lend four zeroed words until the final reply. Echo the
request on completion. Zero rejects a stale reply. K selects the
candidate and child argument list. A missing override continues with a
sibling, then the relative directories, finally the bare executable.
The session adapter stores a handle only for a new session. A failed
write skips flushing, but cannot skip joining. Paths are native Unix
bytes until an interface specifically requires text.

Startup uses eleven words. K owns the selected command, pending probe,
candidate path offsets, proposed installation mode and failure details.
The adapter lends native paths, answers filesystem questions and
invokes the requested provider. Inputs use the parser's line format.
The static web result borrows diagnostic and record storage for one
write. Run ./launch/check.sh for the full comparison or append bench
to refresh paired timings.
