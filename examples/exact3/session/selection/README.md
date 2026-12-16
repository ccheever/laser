# Selection group

Run `./check.sh` with the environment described in [PORTING](../../PORTING.md).
The [group plan](../PLAN.md) fixes the integration boundary. This table is
the intended interface. [Coverage](coverage.csv) records what actually runs.

| Rust item in session/src | K operation or state | Ownership and release |
| --- | --- | --- |
| selection.rs History, Edit, push | SesSelection and ses_select_history | One resident owns the ordered edits, identity references, graph and plan until truncation. Host supplies immutable identity projections. |
| History::len, truncate, current | ses_select_len, ses_select_truncate, ses_select_current | The active prefix alone is readable. Drop retired payloads before reusing a rank. |
| History::before, includes, checkpoint | ses_select_before, ses_select_includes, ses_select_checkpoint | Pure reads of a prefix at the journal and between-turn cursors. API formats the checkpoint. |
| State::locate_mounted | ses_select_locate | Validate the revision before resolving the column against borrowed sources. |
| State::style_selection | ses_select_style | Keep one revalidated site and held identity through the edit. |
| State::show | ses_select_show | Text and current selection share the same read. Absorb after targeted access even on refusal. |
| State::select, shifted_selection | ses_select_query, ses_select_shift | Only a new target or clearing a held selection appends. Current reads apply later shifts on a copy. |
| State::mounted_identity, enclosing_callers, authored | ses_select_identity | Borrow one source graph. Resolve all caller identities or publish no chain. |
| State::selected_node, count_selection_work | ses_select_node | Temporary site and ancestry sets belong to a scan of one scene. Report consumed rows. |
| State::held_use, caller_place | ses_select_use, ses_select_ancestor | A fast path requires the same graph, plan and use location. Rebinding requires a unique use and a complete matching ancestry. |
| State::read_selected | ses_select_read | Guard presentation, revision and membership before inspection or trace. |
| State::published_site, site_of | ses_select_site | Borrow engine site and source table through lookup. Absorb after publication lookup. |
| state/style.rs State::source_at | ses_style_replay | One scratch image per prefix. Refusal discards the candidate. Editing owns declaration compilation. |
| State::set_style | ses_state_style | Stage before rebuild. Commit the tracked preimage, journal and shift only after success. |
| board.rs State::studio, fresh_board | ses_studio | Resident owns the board, bounds and generation. Charge construction even on failure. Retain the original design across edits. |
| State::replay_board | ses_studio_replay | Replay only Studio calls in order. Release a refused replay candidate. |

Rust tests and their fixtures remain in the reference tree. Generated ABI
files and temporary workspaces are build output. Oracle and adapter code
do not contribute ported lines.

## Implemented boundary

* History stores a cursor, identity reference and digest per K row.
  K formats the optional mount with the session host encoder and hashes
  the exact Debug bytes. The adapter supplies the packed identity and
  owns the two growable vectors, including the typed caller graph and
  plan digest. Truncation clears K rows before releasing Rust payloads.
* K resolves test IDs and numbers, counts roots in a preorder scan,
  tracks matching ancestors and finds a unique use on rebind. The two
  temporary hash tables belong to the scan. The adapter interns file
  ranges, row keys and labels. It still calls the engine, resolves
  authored sources, applies shifts and assembles typed answers.
* K decodes opening bytes, checks argument edits, calls the editing
  splice, walks the journal and directs staging, rebuild and tracking.
  Rust owns the replay image allocation, compiler session, checked edit,
  graph and shift construction, staging handle and diagnostic payloads.
* K routes Studio requests and completions, charges each generation,
  controls retention, chooses refusal codes, quotes Studio codes and
  writes refusal text. The host supplies filesystem reads and the Studio
  board and call. Rust still stores the board, preimages and journal,
  and creates the generation path. The K driver lives for one request.
  The adapter assumes each borrowed projection fits a u32 slice.
  The overflow response on generation exhaustion has no stock vector.

## Reproduction

Use the pinned toolchain and writable scratch described by PORTING.
Run `./check.sh k-only` for both Lean builds, three-arm replay and
Wasm. Run `./check.sh negative` to include targeted faults.
`./check.sh bench` writes the paired history samples to bench.json.
The default `./check.sh` additionally runs the stock and linked probes,
validates the saved sweeps and runs both Cargo test matrices. It
writes evidence.json and exits unsuccessfully if either matrix fails.
The full run first restores the original tests after adding the private
probes to its scratch workspace. It builds the CLI for each matrix.
The dependent is exact-session-host-engine.

For a new sample of faults use the per-file command in evidence.json
with SES_PARENT set to the absolute parent directory of this group,
TMPDIR in scratch, and `--out` naming a fresh TSV in scratch. Each trial
builds an isolated Wasm image and runs all affected portable tests.
The check verifies the lines and classifications in the captured TSVs.
`python3 -B oracle/join.py joined` stages a private copy of the lead
build. Its `k-only` mode uses the unmodified registry. Its `registered`
diagnostic supplies the missing renderers and runs all native cases.
For Wasm it runs the archive tests using the archive assembly and stack
size, then counts those alongside the remaining tests on the joined
library. The `wasm` mode repeats just those two builds. Neither mode
writes a shared index in the checkout.

The adapter is 723 lines including replacement snippets, installation
and bypass instrumentation. The other Python and Rust harness sources
in oracle/ are 825 lines including the benchmark. Both counts exclude
test data, portable K tests, vendored code and generated ABI files.
