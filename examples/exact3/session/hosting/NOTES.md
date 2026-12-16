# Joining hosting

Use sources.order and the existing session descriptors in types.lsrk.
Stage tests separately with oracle/render.py. The five joined/ files link
unchanged provider files into the root module. The private helpers of the
host writer, engine verdicts and checkpoint routines must remain together.

The standalone build stages waits/condition with its base_validate import,
carriers/wake as carriers.lsrk and host_edits/lookup as host_edits.lsrk.
The lead assembler resolves these imports from the three groups. The
dependency replay includes jobs and the editing/lines.lsrk provider
needed by host_edits. The full assembly has a separate command in README.md.

## For the lead

The lookup now imports SesHostVisit and SesHostLink. Hosting uses
ses_host_alias_insert, ses_host_launch_complete and SesHostingOffer so
host_edits can export ses_host_link, ses_host_complete and SesHostOffer.
No shared layout edits are needed. Please include hosting in the session
suite's renderers if it is still absent.

We need a shared payload format for Record, Answered, Completion, Place
and Identity. The Debug form omits enclosing callers, so equality needs
the full Identity. For our splice projection the Rust undo owner reads
the private SavedSplice.argument using a one-edit lookup on publication.
K stores presence and the argument flag. The inverse field is unused by
this projection and is set to zero. Undo links and the physical source
edit still live with the Rust owner.

At 31a620780c, checks/oracle/stage.py rejects the vendored contract
syntax/members/test_steps.lsrk. Full editing staging separately refuses
vendor/forma/edit/packet.lsrk. The corresponding groups need to refresh
or reconcile these copies for the full join.
