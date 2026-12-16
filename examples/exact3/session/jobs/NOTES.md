# Jobs integration

Keep the order in sources.order. Stage the shared modules with types.lsrk
using oracle/stage.py. Only the adapter in scratch changes Exact3.

## For the lead

No layout change requested. WorkHandle and OpenVerdict storage, host
record conversion, literal validation and the Forma role vocabulary are
still dependency boundaries as listed in NEEDS.md.

* Work needs a persistent editable slice API in shared/work.lsrk for
  ses_work_add, ses_work_finish and ses_work_result, or an equivalent
  persistent Arena binding in the joined library. Current calls use the
  published Arena functions with a transient prefix on append and a
  one-row view on completion and result. Add a fallible next-ticket
  allocation outside the active table before detaching a task.
* The metadata references need a K payload owner for WorkHandle.url,
  stage name and elapsed time, directory bytes, and OpenVerdict including
  result, optional string checkpoint, findings and text. The current
  session/api schema validates wire fields but retains foreign values.
  A checked append/read by ticket and a release on session drop would
  allow the adapter to stop retaining typed payloads.

* The queue now uses the published design, Unix path and permit records.
  It needs the exact contract_lower::forma_vocab role rows (system flag
  and length-prefixed UTF-8 name in schema order), a reader for the app.json
  forma field with serde_json error and duplicate key behavior feeding
  contract/cli/graph/sources.lsrk's cli_design_path and typed SetStyle/SetToken decoding with the
  editing group's valid_offer. These inputs remain Rust projections.
* Joined and k-only currently fail before jobs with
  `AssertionError: vendor/contract/syntax/members/test_steps.lsrk` in
  checks/oracle/stage.py. The checked copy is 3338 bytes and the
  Contract provider is 3790. Refresh the checks vendor in its group.
  The job stage emits jobs_forma.lsrk with a private join of the
  unchanged Forma providers for grammar and name lookup.
* With only jobs and shared in the lead's assembly the two archives
  build. The replay with --wasm-ld-arg -zstack-size=1048576 fails with
  `Wasm arena loans between modules exclude custom shims and linker arguments`.
  Use the default linker for jobs and shared. That scratch run passed
  80 jobs and 48 shared cases on all four arms.
