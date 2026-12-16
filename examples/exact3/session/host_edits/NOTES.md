## For the lead

Interface repair, December 16. ses_host_argument again has the
signature hosting calls: (rows: Slice[SesAcceptedEdit], count, index:
u32) -> u32, returning the first matching row's splice slot or 0. The
batched search over SesHostVisit rows is now ses_host_visit. The
generated SesHostLink constructor is now ses_host_saved_link because
hosting/tables.lsrk exports its own ses_host_link. With these two
changes host_edits adds no error to the joined build.

The joined build still fails at the current integration head on four
problems outside host_edits. Each was reproduced by ./check.sh joined
with JOIN_EXCLUDE=inspect, which oracle/join.py records as excluded:

* inspect inlines vendor/contract/shared.lsrk, which declares CliRange,
  while editing publishes vendor/contract/cli/shared.lsrk as the shared
  cli_shared.lsrk. The build reports that the shared type CliRange
  conflicts with a declaration in session.lsrk.
* selection and hosting each inline vendor/host/writer.lsrk. HostWriter,
  HostReader, host_write, host_field and nine other items are declared twice.
* The vendored copies of forma/edit/packet, roles and declarations in
  editing, and contract/syntax/members/test_steps in checks, differ
  from examples/exact3. Each group's stage.py rejects the stale copy.
  With current upstream files substituted, editing's forma build lacks
  forma_edit_keep, FORMA_EDIT_LOST and FORMA_EDIT_NO_TOKEN.
* origin calls ses_under_root with six arguments. The two-argument
  version is in the assembly. See resolved_root.lsrk in LEAD-NOTES.


No shared layout change requested. Keep SesAcceptedEdit in types.lsrk.
The original replay reference cannot carry a full usize point. This
group uses a local u64 point and generated link during lookup.
Held must keep the journal, splice strings, head and previous links
alive until truncation or close.

Place host_edits after jobs and editing. Use sources.order and the
normal joined assembly. Consume the same base 007 providers once.
The jobs dependency is ses_paint_publish. The editing dependencies
are ses_edit_splice and ses_edit_changed_lines. The local design cut
uses the two checked functions from vendor/host/build.lsrk.

Add host_edits to the tuple in oracle/suite.py that calls the zero
argument oracle/render.py replay. The group command ./check.sh joined
exercises this order in scratch and records the group counts. The
standalone adapter uses the lead's generated binding installer with
the checks overlay disabled. To combine overlays, apply style() and
undo() from oracle/adapter/install.py to the two hosts modules once
after installing the combined bindings.

The hosting owner must publish the Held journal and the commit,
reopen and selection boundaries. The typed checked edit and mounted
identity dependencies are described in ../NEEDS.md. The host_edits
request slot belongs to one synchronous call. It cannot substitute
for a resident's retained offer table.

On the current checkout the nine-group replay passed 1,968 cases on
each of four targets. Use the lead's replay_source helper in the
large-stack wasm test image to include shared arena providers in the
same module. The combined production library keeps the original imports
and uses the default linker. See oracle/join_replay.py.

For style.rs please publish a held carrier request with a checked
compilation handle, selected identity, lease, staged writer, permit
and generation, plus completion and cancellation for a submitted
commit. The current local SesHostEditOffer carries the mode, journal tag
and SesRequest only. It does not own a cross-call captured callback.

For undo.rs please publish a hosting-owned journal handle with
generation, append and truncate operations, a borrow of the current
head and its predecessor, and a scoped borrow of the file, was,
written, digest and id bytes. The owner must keep them alive across
accepted edits and retire them on reopen or close. The local
SesHostLink contains the one-based inverse index and argument flag.
SesHostVisit adds a u64 point and presence tag. Neither is an
alternative owner of Held or a redefinition of SesAcceptedEdit.
