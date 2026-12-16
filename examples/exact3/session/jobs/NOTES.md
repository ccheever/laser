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
