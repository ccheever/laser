# Command dispatch, verify arguments and quick selection

Run `./check.sh` for direct comparisons and `./check.sh k` to replay
from saved vectors. Run the parent check for the real command binary.

* The binary calls `dt_cli_route` to select an entry and `dt_cli_verify`
  to parse a packed vector of Rust strings. K keeps defaults, proof
  and file indices, flags and numeric slots locally until all arguments
  pass. Errors carry the option index in the high word. Rust renders
  those errors and owns usage text, the other subcommand parsers, host
  interaction, execution and reporting.
* `quick::run` calls `dt_quick_change` for each watched path. K
  accumulates a mask across paths, requests changed programs, replaces
  sidecar suffixes, and publishes selected names through `dt_quick_area`.
  Bit 31 requests the whole corpus. Otherwise slot 17 always requests
  the counter fixture. `dt_quick_reproduce` writes the rerun argument
  string. Rust retains change collection, filtering watched trees,
  existence checks, sorting, deduplication, scheduling and reports.
* Rust lends argument, filename and response storage and releases it
  after decoding the result. The K argument column uses u32 offsets.
  The comparisons use the pinned host with 64-bit usize.

There are 50 Rust adapter lines plus the route expression installed by
the 120-line Python driver, 95 Rust probe lines, 58 K replay lines,
341 shared runner and control lines and 12 shell lines.
