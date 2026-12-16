# Integration handoff

Join the sources in sources.txt with all imports first. Keep one copy of
each import. Stage shared.lsrk, watch_fields.lsrk and the unchanged
base text, digest and table modules as siblings. Prepend the vendored
KS_DEBUG_ESCAPES to the declarations. Use the shared
CliBase and CliWalk declarations. The standalone build stages the Forma
edit packet, ops, requests and cli_fe_window. Omit those extra copies
when the complete producer participates.

## Checker

Use cli_fw_session for mutations and cli_fw_read for queries. The
serialized owner lends a zeroed CliFwStore, CliFwAtom rows, a byte
pool, two u64s per hash bucket and a zeroed verdict buffer. Allow 197
u32s plus two per verdict. Return 4 asks for more verdict words. Grow
bytes on -1 or rows and buckets on -4. Retry with the same event.
Never write the private header or feed copied IDs back across calls.
A state transition can compact and renumber every live entry.

K compares the structural job bytes, pins the pending job, reclaims
unreachable values and updates the verdict and completion tables. The
OS worker owns its independent channel message. A superseded completion
can mark a failed key. Use path components for job equality. Each field
has a little-endian u64 length, each path ends with a zero length, and
both path arrays have u64 counts. Root and directory precede the key,
then inputs, manifests and print. A completion uses the same encoding.

| cli_checker_step op | Action |
|---|---|
| 0 | Made retention |
| 1 | Known after poll. Only result 2 asks for job construction |
| 2 | Resume with key, fingerprint and job. Result 6 starts and sends, 3 sends |
| 3, 4 | Complete successful or failed send |
| 5 | Disconnect |
| 6, 7, 8 | Lost, passed, failed completion |
| 9 | Internal cli_checker_step query only |
| 10, 11, 12 | Busy, seen failed, seen passed |

## Walk and scrub

cli_fw_file takes target equality and previous target presence plus
current existence at stage zero. At stage one pass stamp equality,
previous stamp presence and same device/inode. Stage two takes byte
digest equality. On action 5 update only the stamp. Slot cache identity
uses the params lease. The scanner and classifier return byte ranges.
Never use them after the matching design release.

For cli_fw_touched use status 0 absent, 1 parsed, 2 failed. Only slot
checks accept -4 meaning every chain. Supply token and icon names for row
checking and token names alone for slots. Keep the original snapshot
through verification and the last reply. A forced reopen drops it first.

cli_fw_order takes component tags and cumulative byte and component
offsets. Terminate each present path with tag 0. Append a target stream
only for Some. A missing target sorts before a present empty path.
Select unique for observed inputs and keep all entries for node_modules.
K returns original indices, retaining the first spelling on a tie.
cli_fw_params_key joins the two UTF-8 observations before cache lookup.

cli_fw_render consumes parser leaves as tag and cumulative byte end.
The reader owns the parser generation for the full call. A short result
buffer is scratch until successful retry. Use a distinct pool per
gesture for path, digest, token and CSS identity. Raw flags permit
opaque path or job bytes, and text keys require valid UTF-8.

## For the lead

* Walk needs a revisioned source_graph_base and GraphBase::tail service.
  Supply the ordered sources, package owners, consultations, retained
  base, design dependencies and params lease together. On a design-only
  refresh, reuse the base and replace the tail. Invalidate slots when
  the params lease changes. The graph group publishes frozen rows and
  shared/app_params.lsrk indexes supplied loads. forma_params/words.lsrk
  offers cli_bare and cli_names. This consumer needs the full load.
* Scrub needs one planner call on the immutable CliBase.snap, parsed
  operations, vocabulary and synthetic context. Return a generation
  holding changed texts, class, diagnostics and either folded slot and
  row inputs or the first refusal. Keep CliBase.params live through
  verification. Link the producer's Forma edit packet and request code
  exactly once.
* Checker needs completion for the driver's cli_compile_path_all on
  CliJob.root with mapped false. A request alone cannot determine a
  verdict. The K job bytes and verdicts survive between calls in the
  server's private session. Keep thread start, sends, receives, metadata,
  directory reads and OS path conversion in the host.

No new shared schema is proposed. The watch records are private to
this group. The five library-only cases have supplemental watch-input
coverage. Whole builds and the dependent still use the Rust library.
