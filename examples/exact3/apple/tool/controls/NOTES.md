## For the lead

Audit F1 needs one lead-owned edit. Please apply
[retire-parent-rows.patch](retire-parent-rows.patch) from the Laser
root with `git apply examples/exact3/apple/tool/controls/retire-parent-rows.patch`.
It keeps the parent header for combined.aggregate and removes only the
six obsolete controls rows. At 31a620780c, inventory.coverage_path
already selects controls/coverage.csv. No launcher or inventory code
change is required. The local K paths now resolve from this directory.

I applied the patch in a disposable copy and ran inventory.audit and
combined.aggregate. The manifest covered 274 distinct paths and
117,666 lines. Each controls path appeared once among all coverage
tables and once in aggregate.csv. Every K path in its aggregate entry
resolved. The group gate records any remaining duplicates in
inventory.duplicate_parent_rows.

The combined controls and selection graph builds in the existing order.
The standalone gate uses the shared vendor/plan and vendor/base at the
tool root. The latter matches base snapshot 007. Keep the root oracle,
including reference.rs, replay.py, plan.py and the five adapter Rust
files, when routing the controls gate. The group imports those helpers.
The date harness that compiles a K-generated face is supplemental to
the unchanged Rust timezone test.
