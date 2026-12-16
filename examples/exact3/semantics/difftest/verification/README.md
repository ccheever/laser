# Verification helpers

Run `./check.sh` here for the direct differential, bypass probes,
four replay builds and selected mutations. Run `../check.sh verification`
for the joined suite including the walk and real directory tests.

* Walk generation calls `dt_walk_pick` on current controls. Its upper
  word indexes the borrowed controls. The low word selects a timer,
  long clock, tap or type. The edited RNG state includes every draw.
  `dt_walk_draw` chooses the authored, literal or generated source.
  Rust owns prefix state, literal collection, driver and visited ids.
* Verification calls `dt_verify_list` to request directory entries
  and `dt_verify_files` to publish the ordered sibling indices.
  `dt_verify_readable` renders observations with Exact Num. The Rust
  frontend, property checker, runner, proof subprocess and diagnostics
  still implement the rest of `verify::run`.
* Receipt printing calls `dt_receipt_names` and `dt_receipt_command`.
  K writes into lent space, returning the full required byte count.
  Rust supplies strings, allocates and releases the buffers and retains
  receipt construction, digest and other report lines.

The Rust adapters use 69 lines. The probe uses 79 Rust lines, the
replay 44 K lines and the driver 139 Python lines plus 368 shared runner and control lines.
The shell entry has 12 lines.
