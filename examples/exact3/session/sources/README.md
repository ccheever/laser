# Authored sources and provenance

The frozen descriptors are in ../types.lsrk. See the [lead interface](../README.md)
for the complete public surface. Rows below describe the intended ownership.
Only the [coverage table](coverage.csv) records credit.

| Rust | K | Owner |
|---|---|---|
| Shift::range and new | ses_shift_range, ses_shift_new | Edit owns the range and revision pair. Offsets count bytes. |
| Shift::apply and revert | ses_shift_apply | A selection owns its place, direct caller and outer callers. A failed movement retains the already advanced prefix. |
| Shift::with_graph, advance_graph, with_held and held | ses_shift_advance, SesShift.graph and held | Edit retains the optional graph and identity projections. |
| design_path, Sources::read, read_contracts | ses_sources_read, ses_sources_include | Compiler lends the reached graph. K filters builtins and pins before host reads. |
| Sources::name_at, text, file_revision, root, app_design, local_imports, contracts | ses_sources_find, ses_sources_entry | Snapshot owns an ordered index and validated text spans. |
| Sources::accept, revision, contract_revision, publication_contract_revision | ses_sources_accept, ses_sources_revision | Writer publishes new graph digests only after a successful update. Compiler owns its publication label. |
| Sources::check_files_except, verify, public_error | ses_sources_check, ses_sources_verify | K chooses files, checks bytes and writes diagnostics. |
| Sources::identity, mounted_identity, caller, resolve, test_ids | ses_sources_resolve | Selection owns its caller evidence. Syntax provider owns parsed extents. |
| Provenance and DevelopmentLocations | ses_provenance_request, ses_provenance_callers | The engine owns its scene and development data. Readers receive projections without mutating a turn. |
