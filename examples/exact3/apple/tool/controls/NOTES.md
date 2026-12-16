## For the lead

The controls assignment now requires a local coverage.csv. The parent
coverage.csv still lists these six paths. Please switch inventory.audit,
combined.aggregate and the controls launcher to controls/coverage.csv,
controls/check.sh and controls/evidence.json at integration and retire
the root copies of the rows. Count each path once. The shared types,
entry signatures and join order need no change.

The combined controls and selection graph builds in the existing order.
The standalone gate uses the shared vendor/plan and vendor/base at the
tool root. The latter matches base snapshot 007. Keep the root oracle,
including reference.rs, replay.py, plan.py and the five adapter Rust
files, when routing the controls gate. The group imports those helpers.
The date harness that compiles a K-generated face is supplemental to
the unchanged Rust timezone test.
