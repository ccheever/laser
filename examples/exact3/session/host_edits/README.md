# Host style edits and inverses

[Coverage](coverage.csv) covers two private modules of exact-session and
their two Rust test files. Both source ports are partial. K owns decisions
and byte algorithms within a synchronous offer. The resident still needs
the surrounding host, compiler and journal owners to run without Rust.

## Interface and state

Offsets count UTF-8 bytes. Journal points count accepted entries. Links
are one-based so zero can represent absence. [SesHostLink](lookup.lsrk) stays with the saved
splice. SesHostVisit lends a batch of journal points and links to K.

| Rust item | K counterpart | Ownership at the adapter |
|---|---|---|
| Running::edit_style, style_selection | ses_host_select, ses_host_read | K gates held selection and refusal order. Rust still resolves named targets, calls the typed reader and inspector, validates the mounted identity, builds the record and charges the send. |
| Held::styled | ses_host_style, ses_host_revision, ses_host_offer, ses_host_complete, ses_host_reply | K chooses the carrier route, checks revision and permit observations, advances the outstanding request, and decides acceptance, restore or refusal. Rust keeps the selected target, checked compiler result, permit, writer, lease, staged candidate and host callbacks. |
| Held::shift_selection | ses_host_shift | K gates changes on growth and identity difference. Rust applies the authored shift and appends the optional identity to Held. |
| protocol_refusal, protocol_error, edit_refused | ses_host_refusal, kind 5 | K writes the protocol message. Rust supplies Debug of Answered, builds Diagnostic and Fix, preserves revisions and serializes Answer into Said. |
| AcceptedEdit with point, id, source, head and previous, AcceptedEdit::saved, Held::undo_head | SesHostVisit, ses_host_saved, ses_host_head | K checks availability and computes the head through an inverse or barrier. Held retains the edit vector, IDs, payloads and predecessor indices until truncation or close. |
| UndoEdit::Splice, Barrier, SavedSplice with splice, undid and argument, new, style, argument, design | SesHostLink, ses_host_saved_link, ses_host_path, ses_host_design, ses_host_splice, ses_host_saved, and for paged inputs ses_host_scan, ses_host_hash, ses_host_write | K selects an inside path spelling, finds the UTF-8 cut, hashes the file and fills three separate loans and sets argument and inverse links. Rust canonicalizes paths and retains the SourceSplice strings. |
| argument_splice | ses_host_visit, ses_host_argument | K searches the prefix in order. The adapter projects up to 64 SesHostVisit rows per call and borrows the chosen splice from Held. Hosting calls ses_host_argument over the shared SesAcceptedEdit rows it retains, with the argument slot set only for a saved argument splice. |
| Running::undo, undo_with, Held::undo | ses_host_undo, ses_host_expect, ses_host_inverse, ses_host_offer, ses_host_complete, ses_host_shift, and for paged inputs ses_host_window, ses_host_scan, ses_host_write, ses_host_hash | K checks eligibility and expected ID, validates the saved digest, generates the inverse and signed lines, and dispatches replies. Rust borrows the head, record and carrier, executes the writer and commit, increments sent on growth and builds Said. |
| InverseInputs::journal and file, UndoInputs | input loans to ses_host_inverse and the offer | Rust implements both reads. The probe counts visits including refused attempts. |
| source_moved, nothing_to_undo | ses_host_refusal, kinds 4 and 1 | K writes the message and recovery suffix into a caller loan. Rust supplies typed fix commands and diagnostics. |

[Style](style.lsrk) holds the outstanding SesRequest, journal tag and route
in a single SesHostEditOffer updated on completion. The adapter uses one local slot per synchronous invocation.
It cannot resume an offer in another process. A stale completion returns
zero without advancing the request. [Splice](splice.lsrk) publishes a
digest, cut and replacement only on success. Discard scratch output
after a negative status. Each direct text loan and offset is limited to u32, and larger inputs go through the paged exports. Journal points and links use u64. Some
Rust conversions still assume a representable size and a valid saved
journal. The full host must enforce these invariants before handoff.

## Checks

Use the toolchain environment in [PORTING.md](../../PORTING.md), with
RUST_TREE pointing at the reference checkout. Run from this directory.
All Cargo builds use offline locked resolution. The scratch overlay
copies the tree, installs the generated bindings and rewrites only the
two assigned implementation bodies. Both original test files stay intact.

| Command | Scope |
|---|---|
| ./check.sh | Build and verify both targets, run vectors and seeded changes, compare live observations, run the package and dependent stock and linked, then test binding omissions and replacements. Write evidence.json. Fail on a missing run, different failure names or counts, a bypass, or any comparison mismatch. Report a nonzero stock suite separately. |
| ./check.sh k-only | Verify, build and run the committed replay on four targets without a Rust tree. |
| ./check.sh differential | Regenerate the private lookup inputs, run the portable checks, random comparisons and 16 changes. Writes only the first two rungs. |
| ./check.sh joined | Build the lead's combined library and replay all participating groups in scratch. Requires the full session checkout. Writes oracle/joined.json. |
| ./check.sh mutations | Run the five kmutate sweeps in the Cargo target and repeat the three repaired misses. |
| ./check.sh overflow | Compare empty and nonempty lookups at usize::MAX with all four combinations of overflow checks and debug assertions. |
| ./check.sh bench | Print the paired lookup samples and write bench.json. |

The [evidence](evidence.json) distinguishes a match with stock from
a clean integrated result. Only a clean run can support rung 3. Each
of the 22 adapter bindings is checked for omission, corrupted return
and substitution of the original Rust method. Each of seven text
operations receives a million generated comparisons. The generator
uses the pinned splice_range, plan_digest and changed_lines bodies.
It uses reference formulas for the route, ID, revision and message
checks. See [overflow results](oracle/overflow.json) for the separate
Rust configuration matrix.

The isolated mutation experiments use [their original WebAssembly
runner](oracle/mutation_wasm.js). The group and joined replays use
the lead's current runner. [Sweep records](oracle/sweeps.json) hash
the compiler pin, implementation, actual rendered tests, providers,
vectors, vendor tree and measurements. A changed experiment needs
another sweep. Run python3 oracle/sweep.py with the changed module
names, review the scratch TSVs against mutation-survivors.tsv, copy
the reviewed results to oracle and refresh the manifest with
python3 oracle/sweep_inputs.py in the original sweep workspace.

The K group contains 589 implementation lines excluding vendors.
The oracle contains 2,154 lines of Rust, Python, JavaScript and K
outside oracle/adapter and 750 lines of adapter and injection code
inside it. These counts exclude recorded data, generated bindings,
reproducers and check.sh.

See [research](research.md) for the limits of the evidence and
[notes for the lead](NOTES.md) for assembly.

### Darwin test environment

The unfiltered package includes fixtures that use absolute temporary
paths. With LANE_ROOT set on Darwin the Cargo runner for this target
restricts file writes to the lane and device streams. This also blocks
the privileged system ps used to inspect lease owners. Expect fixture
creation and lease failures on this machine. The focused filters and
the dependent avoid those hard-coded fixture paths and run directly.
The browser tests require Bun, the pinned Playwright package and the
resident Chromium carrier. The harness does not install them. When the
pinned package is in the local Bun cache, ../checks/oracle/adapter/browser.py
links it into the scratch tree and the nine ignored undo cases run
unchanged with --ignored. Their per-test K returns are recorded in
evidence.json as rung3.browser_trace.

Text and diffs above 1 MiB use the paged exports in
[parts.lsrk](parts.lsrk): ses_host_scan, ses_host_write, ses_host_window
and ses_host_hash. Each loan is at most 1 MiB and absolute positions
are u64, so no single input is limited to u32::MAX bytes. The adapter
chooses this path by size. SES_PAGES=1 forces it in the binding
controls.
