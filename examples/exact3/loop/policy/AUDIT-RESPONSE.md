# Policy audit response

The independent run reported 237 matching answers and no incorrect
production answer. Both source rows remain partial at rung 2. All
four test rows remain replayed there. Only Linux x86-64 was available
for this response. The macOS arm64 rerun is outstanding.

## Findings 1 and 2

The pinned Rust methods in the differential executable generate
oracle/review.jsonl. Every check recomputes these answers byte for byte
and exercises their K replays. The reviewer mutations are in
oracle/review_faults.py. Each source first passes its focused replay.
An edit must then fail a named Wasm test. A hash failure cannot count.

| Edit | Input or check |
|---|---|
| M1 | The unit file loop/tables/units/u.toml with check='c' and paths=['//'] leaves the missing path empty. Cases also exercise '/', empty, exact, and nested paths. |
| M2, M3 | A wildcard accepts an empty or single-component middle. A leading slash in the middle and a deeper path both fail. |
| M4 | An indented raw owner header differs from the same header at column one. The raw comparison trims only trailing whitespace. |
| M5 | The original revision replay exercises the read-error source selection. |
| M6 | Removing negative growth from a piece with escaped controls in its name must reproduce the exact failure bytes. Cases include ordinary text, NUL, U+0001, U+0002 and all three together. |
| M7 | The indexed lookup replay checks exact paths and shorter and longer candidates. |
| M8 | The packed changed names leaf and /next leave a slash after the first span. Only a longer path such as leaf/x establishes deletion below leaf. |

M4 and M8 both change observable answers. All eight edits fail
focused replay. See oracle/review-faults.json. Additional revision
cases follow a link to a second link whose own bytes are readable,
unreadable or invalid UTF-8. Following the second link would return
a different error.

## Finding 3

The failing queue gate runs in the unmodified stock library before
an adapter is linked. Its underlying macOS failure remains undiagnosed.
Cargo now runs both selected binaries with --no-fail-fast. The script
checks both summaries and process status, compares every case across
the three builds and requires all extra capture cases to pass. Only
the two named stock gate panics at the reviewed source lines qualify
for a matched failure. Each build reports its failures separately.
A matched failure is still a failed Rust case.

oracle/cases.json identifies the vectors for each capture test. Only a
failed gate can leave its own calls unreached. Such omissions are
recorded, and the complete fixed corpus still runs. Passing cases
require exact equality. Synthetic regression cases check that a changed
failure, status or capture is rejected.

An independent adapter test uses the real Rust fixture, K library and
all policy entries without invoking the gate. It checks an 8192-byte
first package answer and the order and number of callbacks through
buffer growth. It must pass normally and fail when each entry is
disabled. The original passing cases still run the disable probes.
The post-call substitution checks separately reject returning a
stock answer after calling K.

## Finding 4

The core and ledger manifests needed the earlier owners.lsrk. The
reverse application of a zero-context Git diff depended on the host
patch utility. The reviewer observed different bytes on Apple patch.
There is no host patch step now. oracle/stamp.py uses exact line ranges,
including zero-length insertions, and checks both coordinates and the
replacement bytes. I checked the reconstructed owners and transition
files against the Git blobs from 78caf148ab and ef85bbc270. The
original manifests are unchanged. The archived driver is data only.
The current driver, sources, tests, results and compiler identity have
a separate review manifest.

Seed 73 covers the four files with new cases. The owner rerun adds a
hexadecimal digit boundary and competing malformed positional rows.
The transition rerun adds raw string and character escape lookahead.
The two equivalent edits have entries in mutation-survivors.tsv.
The changes.lsrk loop with an inclusive upper bound timed out twice.
On an empty slice base_scalar returns a zero next offset at EOF.
oracle/review_loop.py isolates this loop and confirms Pilot exhausts
fuel. The native entry was invalidated. This is recorded separately
from ordinary refusals.

## Findings 5 and 6

The six duplicate rows at loop/coverage.csv lines 15–20 belong to
the lead. NOTES.md specifies the deletion. The group ledger contains
each of the six paths once. The combined check first fails on another
duplicate group, inventory. Wasm ran here and in the independent
audit. No platform skip is needed.

## Remaining scope

See coverage.csv and README.md for storage loans, Rust API differences
and external services. The policy group check and the unfiltered
crate comparison are separate. The previous full-crate failures are
preserved in oracle/full.json and oracle/full-failures.log.

## Memory follow-up

The second change removes aggregate packing from coverage, streams
large owner queries and their diagnostics through lo_policy_page and
returns inventory read errors by K-selected ID. The paired test
compares against the pinned Rust methods at 65536 and 131072 bytes
and their neighbors, then at 4294967312 bytes for a matching path.
It also tests split UTF-8 output and an error of 262146 bytes. The
new wide.lsrk sample rejected all ten edits after adding the
two-word empty-table case. The two new substitution controls reject
a Rust fallback after a successful call to either new K entry.

A single TOML file, parsed text projection, authorization pool or
inventory metadata pool exceeding the u32 ABI still needs a paged
parser or projection. These remain explicit limits of the partial
rows. The large successful lookup does not establish that a 4 GiB
error allocation or a source token that long would work.

## Gate simulation on the Linux binary

After a passing run with CARGO_TARGET_DIR retained, run
`python3 -B oracle/gate_probe.py`. It removes every recorded call
from the two gate cases in a scratch copy of the trace. In this
stricter simulation 131 of 142 distinct captures remained. The
comparator listed the other eleven as unreached. It still found a
passing original for every entry and verified eleven disabled-entry
failures against those originals as well as eleven against the
independent test. In particular, the fold-and-append rejection
exercised authorize and shared, and the scalar fold exercised
validate. The real Linux comparison recaptured all 142 inputs.
