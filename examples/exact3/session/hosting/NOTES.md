# Joining hosting

Use sources.order and the existing session descriptors in types.lsrk.
Stage tests separately with oracle/render.py. The five joined/ files link
unchanged provider files into the root module. The private helpers of the
host writer, engine verdicts and checkpoint routines must remain together.

The standalone build stages waits/condition with its base_validate import,
carriers/wake as carriers.lsrk and host_edits/lookup as host_edits.lsrk.
The lead assembler resolves these imports from the three groups. The
ten-group replay uses the default Wasm linker because cross-module arena
loans exclude the custom stack-size argument used by archive.

## For the lead

Please include hosting in the renderer list in oracle/suite.py. The command
`python3 -B oracle/join.py --replay` uses the lead assembly order and selects
only hosting's cases. Six names now start with ses_hosting_ to avoid
collisions with host_edits. No change to the 49 session layouts is needed.

We now retain SesAcceptedEdit rows and use ses_host_argument. Please expose
a way to read the private SavedSplice.argument and undid values when
converting those edits, and a shared payload representation for Record,
Answered, Completion, Place and Identity. The saved splice reference
currently selects a single Rust payload. undo::argument_splice checks that
one element's private argument flag. The Rust provider also handles inverse
metadata and performs the source edit. The K host provider still lacks a
wire and Debug representation for the entire graph. The Identity Debug
form omits enclosing callers, so equality currently uses complete wire data.
