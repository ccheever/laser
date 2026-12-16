# Dispatch integration

## For the lead

- Please remove the eight dispatch placeholders from the parent ledger
  when integrating this group. The parent currently stops at inventory
  with `('inventory', 'rows in both ledgers')`.
- Keep the 89 published layouts. Please publish a common ID convention
  for LoSubset.units and LoSubset.flags, including which text and span
  tables they index. Preserve the order and repetition of flags.
  The CLI and record writer need to read those same IDs. Dispatch currently
  returns sorted catalog indices, cumulative flag ends and flag bytes.
- Please publish a way to stream or page a catalog past 65,535 units and
  1,048,575 labels without losing last-ID lookup or sorted refusal order.
  The first limit is reproduced by `python3 -B repro/check.py`.
- Please specify the publication request for a LoHourlyRecord with
  LoCommand, LoSubset, LoTimeout, capture and trace tables. The K record
  fold now publishes coverage bits, ordered indices, a sorted publisher
  histogram and work totals. Rust still transfers the final value to
  logs::publish and supplies the serializer.
- Replay operation 2 needs to return the layout and the table of measured
  timings in a form dispatch can retain through execution. Defects needs
  to supply wrapper_run_allowance for a platform and readings as an
  optional LoDuration. Please assign its query number. The defects run
  repro only checks for the module, not a proposed operation number.

## Staging

The two lead cases can use `lo_dispatch_one_browser() -> u32` and
`lo_dispatch_worker_error(reason: Slice[u8], edit dst: Slice[u8]) -> u32`.
Give the second UTF-8 Display text of the io::Error and room for 100
extra bytes. It returns the length or 0xffffffff for a short loan.

Merge imports before joining the files in `order`. Use the shared
unit_catalog, tree_digest and process_output modules and the original
types. The remaining imports are text, digest, schedule (admission)
and storage (the storage order). Standalone checks use snapshot 007
and stage process policy. Keep the vendored digest in its own module
because its indentation differs. The single call to
`lo_dispatch_record_stem` now includes SHA-256.

The differential core is the first five files. The next three form the
owner, followed by the projection file, record fold, selection and
allowance. The twelve-file graph is built by oracle/record.py. The
failure probes in repro/ are separate from that graph.
