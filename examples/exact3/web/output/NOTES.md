# Web output integration

## For the lead

No record additions. The default lexical order works. Include sanitize to
provide web_escape_inline_style. The five-group join of chunks, sanitize,
images, records and output passes laser check. Use one copy each of the
base 006 digest, JSON, number and text functions. The Contract agent and
delivery dependencies have separate native libraries, staged from
oracle/adapter/vendor so their private imports cannot enter the web join.

- Pass ordered fields and offsets to web_open_document as in document.lsrk.
  Flags 1, 2 and 4 mean title present, description present and editable.
  The script byte count includes shape data and activation.
- Pass the full file keys followed by authored asset keys and exclusive
  end offsets to web_output_agent_attach. A length of 28 is the sidecar
  key. A longer result is the overlap diagnostic. A negative result
  rejects the entire draft. Only attach a public projected manifest.
- web_measure_brotli_parallel receives revision text with exclusive ends,
  raw lengths and a WebMeasure tag. Its count selects a prefix of the job
  indexes. Totals hold distinct input bytes and worker count.
- web_output_write consumes a private eight-word job initialized to zero.
  The caller fixes sorted names and flags for the attempt. Bits 0 and 1
  denote file bytes and a fingerprint. Reserve the job for one nonzero
  epoch. Each effect must return [serial, epoch, handle, failed, 1, cached].
  See publish.lsrk for operations. After status 3 use the current request
  once. Status 2 rejects a stale or malformed completion. Only status 0
  publishes. Cancellation is signalled when draining a pending call.
  The host may retire the job after status 0, 4 or 5. Never reset the
  epoch for another job with the same resources.

- Before web_output_write, pack in-memory names followed by published
  asset paths in authored-key order. web_output_inventory returns the
  number of distinct exact paths in byte order. Rows contain alternating
  one-based file and fingerprint handles, each relative to its own input.
  Zero is absent. The last fingerprint for a repeated path wins. Pass
  the corresponding prefix of flags to the writer. Check folded conflicts
  on the resulting exact names before starting a publication job.

web_output_digest consumes handles from the inventory. The fingerprint
digest wins on a shared path. web_output_result consumes raw and compressed
counts in inventory order, checks their cardinality and policy, and writes
the result object before rename. The summary uses only the committed count.
The WebArtifact and WebMeasurement records come from types.lsrk unchanged.
web_output_error uses the same operation codes as web_output_write.

Measurement uses web_output_step to retire the worker's prior job and
assign the next one under the same host lock. A negative two identifies
the first codec refusal and negative three a later one. Zero ends that
worker. A positive value is a one-based entry in the dispatch list.
web_output_collect validates that each first occurrence has exactly one
job, then expands codec counts back into input file order. RawOnly has no
jobs. Rust converts the returned sizes to the public test map if needed.

web_output_delivery_order validates the caller's sorted UTF-8 names
and merges delivery.js and delivery.json. Its tags 0 and 1 select
the configuration and script. Other tags are input row indexes plus
two. Pass the selected source loan to web_output_delivery_entry. The
key length is explicit, including for names with a trailing zero byte.

web_output_agent_packet handles both the rejected Contract plan and
the projected public manifest. Metadata is status and split byte offset.
Status 0 returns key then bytes. Status 1 reports projection failure
before collisions. Status 2 reports a collision. Both errors return
message then repair. The host must discard a negative writer result.
