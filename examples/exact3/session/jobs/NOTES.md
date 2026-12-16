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
* Work metadata is now local to jobs. We still need a lossless K
  session/api owner for the arbitrary JSON result and diagnostic list
  inside OpenVerdict. Supply an append by ticket, a borrowed result
  and finding visitor, and release on session close. The K wire schema
  alone cannot retain these foreign subtrees. The directory, URL,
  stage, elapsed time, text and string checkpoint now use K ranges.

* The queue now uses the published design, Unix path and permit records.
  It needs the exact contract_lower::forma_vocab role rows (system flag
  and length-prefixed UTF-8 name in schema order), a reader for the app.json
  forma field with serde_json error and duplicate key behavior feeding
  contract/cli/graph/sources.lsrk's cli_design_path and typed
  SetStyle/SetToken decoding with the editing group's valid_offer. These inputs remain Rust projections.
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
