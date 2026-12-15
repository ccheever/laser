#!/usr/bin/env bash
set -eu
python3 oracle/stage.py .
python3 join.py > bake.lsrk
cat oracle/limits.lsrk oracle/index_tests.lsrk oracle/index_export.lsrk >> bake.lsrk
cp vendor/base/text.lsrk text.lsrk
"$LASER" build bake.lsrk --dev --lean --target=wasm32 --wasm-export laser_cli_bake_catalog --wasm-export laser_cli_layout_fragments --wasm-export laser_cli_audit_index --wasm-export laser_cli_tree_members --wasm-export laser_cli_bake_memo --wasm-export laser_cli_layout_text --wasm-export laser_cli_bake_turn --wasm-export laser_cli_bake_live --wasm-export laser_cli_bake_projection --wasm-export laser_cli_audit_finish --wasm-export laser_cli_bake_read --wasm-export laser_cli_bake_scope --wasm-export laser_cli_layout_dimension --wasm-export laser_cli_tree_slot --wasm-export laser_cli_layout_leaf --wasm-export laser_cli_tree_frames --wasm-export laser_cli_bake_preorder_ids --wasm-export laser_cli_lint_request --wasm-export laser_cli_bake_schedule --wasm-export laser_cli_bake_store_closure --wasm-export laser_cli_bake_check_finite_args --wasm-export laser_cli_layout_measure --wasm-export laser_cli_tree_builder_new --wasm-export laser_cli_lint_at --wasm-export laser_cli_page_answer --wasm-export laser_cli_host_fact_answer --wasm-export laser_cli_bake_deps_ready --wasm-export laser_cli_bake_reads_store --wasm-export laser_cli_resources_reading_clock --wasm-export laser_cli_midi_shape --wasm-export laser_cli_activities_shape -o bake.wasm
python3 -c 'import subprocess; subprocess.run(["node","oracle/wasm.js","oracle/vectors.tsv","audit"],timeout=18,check=True)'
