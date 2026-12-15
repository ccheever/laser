# Apple command diagnostics

This group owns the failure, library entry points and command dispatch
in the six paths in coverage.csv. The table gives the interface and
ownership plan. Coverage and evidence track what runs.

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| failure, Failure, Result, Usage, Environment, Findings, Admission, Internal, Compile | AtFailure and AtResult in ../types.lsrk, at_failure_class | Job owns one payload per active tag, including the ordered findings or compile error |
| CHECK_FAILED, ENVIRONMENT | at_check_failed, at_failure_outcome_of | K owns both Apple diagnostic rows |
| Failure::usage, environment, From of String and &str | at_failure_new | Caller lends text, job retains it until publication |
| Failure::finding, check_failed, compilation_refusals | at_check_failed, at_compilation_refusals | K builds command fixes in input order |
| Failure::class, outcome, outcome_of | at_failure_class, at_failure_outcome_of | K selects class and writes the refusal with the selected argv |
| Display, From of Failure for String | at_failure_display | K formats locations and separators, compiler supplies its own error representation |
| root, tool_command, raise_open_file_limit | at_root, at_limit, at_run | K requests workspace resolution and process limits, host performs OS calls |
| strings, run, sdk_tool, terminate | at_strings, at_run, at_sdk_tool, at_terminate | Command owns argv, raw captures, status and first failure |
| swift_module_cache, run_swift | at_swift_module_cache, at_run_swift | Job owns override or derived path and extended command |
| artifact | at_artifact | K consumes file bytes and emits relative path, length and digest |
| envelope, envelope_of | at_envelope_of | Command owns the receipt, outcome and ordered fixes until transfer |
| build_request, test_request, build_request_from, target | at_build_request, at_test_request | K checks host and target before borrowing child build or test job |
| qualify, SUITE, qualification_outcome | at_qualify, at_suite, at_qualification_outcome | K orders cleanup, child, evidence and artifact requests, then publishes findings |
| AppTarget, parse_app_target, USAGE, operation, main | at_parse_app_target, at_operation, at_main | Command chooses the first error or child, captures its result and orders output and exit |
| admit, admit_ios_plan, IosAdmissionRefusal | at_admit_ios_plan, AtIosAdmissionRefusal | Admission group |
| build, interactive, launch, ledger, ratchets, selection, simulator | at_build, at_select_simulator, at_schedule, at_ledger_of_link_map, at_ratchets_check, at_selection_required_inputs, at_simulator_start | Respective product, device, measurement, symbol and selection groups |
| calls_wire, order_file, recorded_canvas | external wire source, at_validated_order_file_parse_bytes, at_recorded_canvas_commands | External package, ordering and canvas groups |

Use ./check.sh with the lane environment and RUST_TREE pointing at the
reference. Use ./check.sh build for K alone and ./check.sh bench for
the paired workload. Scaffolding is excluded from the port totals.
