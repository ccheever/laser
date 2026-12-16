# Published package loans

The eight TSV files preserve the raw, seeded samples on the changed
implementations. From the package directory, use

    ./oracle/sweep.sh package_job providers provider registry directory staging compiler_job sdk_store

Each file has five changes at seed 1024. The fast stage uses the relevant
Wasm assertions. A change that passes it runs the full native replay.
The previous manifest is in ../audit-samples/previous.json. Unchanged
implementations retain their older samples. The current manifest pins
the current replay inputs and the raw samples. The final full replay runs
the four changes below again as named controls. The TSV files retain
their original outcomes.

| File and line | Control in ../faults.py | Test that now rejects it |
| --- | --- | --- |
| providers.lsrk 15 | provider_text | test_at_provider_module_utf8 |
| provider.lsrk 50 | case_prefix | test_at_sources_fit |
| provider.lsrk 72 | short_header | test_at_sources_fit |
| package_job.lsrk 107 | orphan_purpose | test_at_orphan_purpose |

The first three mutations exercise an invalid UTF-8 module that also
encodes a path, a full case output window and a short surface header.
The fourth attempts to accept a purpose with no value. All four pass on
the original implementation and fail individually on the altered copy.
Both the initial and final registry sweeps rejected all five changes.
The initial Wasm runner exposed imported private helpers at the boundary.
That attempt seeded no faults and receives no credit. The repeated runs
keep helpers private. An incomplete scratch projection also failed before
seeding and was retried with the original plan files in scope.

The local samples began on the joined plan and provider sources. The later
rows extended the join with Swift paths, framework rows, Swift arguments
and SDK maps. The final check uses the combined order for all rows.
