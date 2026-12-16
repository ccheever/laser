## For the lead

The publisher now uses shared/shown.lsrk. One session owns the
snapshot slot and a batch of up to 64 one-based part handles. The
payloads stay in the K word arena until application finishes. The
native bridge calls queue.settle before Snapshot::apply. Release
the taken handles even on failure. CeSpan child ranges come from
shared/epochs.lsrk. CeProjectionLoan has no operations to read,
compare or apply a typed exact_scene::Snapshot, Tables or Sides.
Supply item(id), entry(visit), typed equality and apply including
Entry removals at the live generation. The row still needs those
providers. The projection candidate boundary is in publish.rs.

The group needs a retained callable slot on the session for
RowPairConfig.collect, plus an operation to borrow held Tables,
optional RowPositions, Numbering, parent ids and a Revision, call that
slot and transfer replacements. Preserve a custom callback until a
later take. Supply the scene loan with item(id), entry(visit),
apply(revision) and typed side equality. For the view, expose the
ordered covered SlotIds and a commit of the new ordered keys, and a
staged projection with its tables, numbering and native installation
operation. These are requests to the owning groups. The frozen
declarations are unchanged.

The production join takes join.list. The standalone build additionally
takes scene types, scene row_pairs and the engine matcher from the
copies in oracle/standalone.list. The full 185-input combined.assemble
graph at e8e8008207 passed laser check. The engine group owns
ce_engine_revision and ce_collect_core_row_pairs. Install its default
collector once. The standalone bridge patches that body in scratch
lib.rs. Do not reapply it over another engine patch.

Use --owner CePublishQueue for the native archive. Its two private
numeric row layouts are declared once in rows.lsrk. The publisher
adapter uses the generated host::Session and requires the owner
bindings. To combine with projection, see oracle/project.py. The
default check keeps the stock projection as a control. Use the
publish and publisher patches in oracle/adapter/install.py with the
same binding name. Test attribution in observe.rs is optional for
timing only. Header keys carry generation high and slot low, and
the merge orders them by slot and then generation.

The stock contract fixture in engine/core-link/tests/fixtures/body.expr
omits Links.clipboard. Neither the fixture nor its test is modified.
