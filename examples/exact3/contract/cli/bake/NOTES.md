## For the lead

The ten physical line counts at the pin sum to 3,916. The initial group
table counted each trailing newline as an extra empty line. No change
to shared.lsrk requested.

The join currently exports 21 pure writers. The small per-group build
imports base_validate and base_scalar from a staged text.lsrk and
selects declarations from unchanged copies. Reuse shared plan-analysis,
plan-value, layout-unit and numeric declarations once when joining groups.
The interfaces in README.md for session publication and layout remain
targets. The current driver still supplies those operations. See the three
minimal dependency callers in repro/ for the missing kernel names.
The sparse view loan uses sorted wire IDs and edge spans. The two
new writers select component fills and lower leaf sizing, including
the default canvas dimensions. See README.md for transport details.
The check uses the lead's stock scratch-copy helper and compiler.py.

Both full runs on compiler 91ed8193 failed the same 116 contract
tests, including the six runner cases in scope and the Forma budget.
All 19 dependent tests passed in both runs. The full check remains
red. No Rust tests or shared ledgers changed.

Update 6 adds view_index.lsrk as an imported sibling of the joined
root. Stage that file unchanged beside text.lsrk. CliBakeEntry is
local to bake. The public session handle in shared.lsrk still needs
a home for the K resource table (the catalog field in the adapter)
and typed Value, Code, StyleOp and fragment storage from the producing
groups. There is no LEAD-NOTES.md naming shared modules yet.
