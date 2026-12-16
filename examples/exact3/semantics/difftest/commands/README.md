# Command dispatch, arguments and quick selection

Run `./check.sh` for direct comparisons and `./check.sh k` to replay
from saved vectors. Run the parent check for the real command binary.

* The binary calls `dt_cli_route` to select an entry and `dt_cli_verify`
  to parse a packed vector of Rust strings. K keeps defaults, proof
  and file indices, flags and numeric slots locally until all arguments
  pass. Errors carry the option index in the high word. Rust renders
  those errors and owns usage text, corpus and explore file handling,
  host interaction, execution and reporting.
* For random, numbers, arith, types, lowering and expansion the binary
  calls [dt_cli_trial](trials.lsrk) once to initialize a job, once
  per token and once to finish. K owns defaults, option selection,
  numeric conversion, the directory decision and refusals. Rust holds
  the paths selected by K until publication. Dropping an unsuccessful
  job releases all pending paths. The finish request can ask for the
  project corpus. A separate dt_cli_show call parses one decimal seed.
* The quick adapter passes dt_quick_base the first seven bytes of
  each token. That distinguishes the six-byte flag from every longer
  string. K requests the next whole revision even when it starts with
  a dash. Rust keeps the selected string until the change query.
* `quick::run` calls `dt_quick_change` for each watched path. K
  accumulates a mask across paths, requests changed programs, replaces
  sidecar suffixes, and publishes selected names through `dt_quick_area`.
  Bit 31 requests the whole corpus. Otherwise slot 17 always requests
  the counter fixture. `dt_quick_reproduce` writes the rerun argument
  string. Rust retains change collection, filtering watched trees,
  existence checks, sorting, deduplication, scheduling and reports.
* Rust lends argument, filename and response storage and releases it
  after decoding the result. The K argument column uses u32 offsets.
  Rust supplies its target width for count and batch values. Both
  widths are tested on the 64-bit host. Seeds always use u64.

The group uses 110 Rust adapter lines plus the route expression,
194 Python staging and comparison lines, 197 Rust probe lines, 125 K
replay lines, 341 shared runner and control lines, 63 mutation sample
lines and 12 shell lines. Generated bindings and vectors are excluded.
