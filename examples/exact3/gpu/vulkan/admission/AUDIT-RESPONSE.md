# Admission audit response

This response covers the review of 9103dc16d5cb37d3b95b3661a8d7c67b4f439efe.
The production rows remain partial. The differential evidence supports
rung 2. Only the coordinator can record independent confirmation.

## F1. Component arithmetic

Before the K change, the new Rust comparison reported eight disagreements
in twelve cases, with code 74 for accepted pipelines. At each of
0x3fffffff, 0x40000000, 0x40000001 and 0xffffffff the vertex-only and
paired cases differed. The fragment-output controls agreed. The fixture
keeps the original 64-component limit. See audit_interface_locations in
oracle/frames.in and the resulting select and frame vectors.

gv_admission_pair now checks interface compatibility first and evaluates
the vertex and fragment counts in Rust order using wrapping u32 addition
and multiplication. The live bridge requests notification before output
is written when a checked expression would overflow. The caller's rustc
overflow setting determines whether to panic or resume with wrapping.
oracle/overflow.py recompiles the pinned expressions and exercises the
bridge with checks on and debug assertions off, then with both settings
reversed. The tests include the image product and descriptor counters.

## F2. Previously accepted edits

Run `./check.sh audit` to compile the control and each of the 17 edits
in oracle/challenges.py. The control passed. All 17 edited libraries
compiled and failed fixed-vector replay. The driver compares return
status and every word. It skips private guards for this experiment.

| Edit | Distinguishing input or result |
|---|---|
| M2 | Both 7 by 4 and 4 by 7 passes, with scissors on and across both boundaries. |
| M3 | DrawIndexedIndirect with maintenance5 present and robustness2 absent returns 45. |
| M5 | Buffer sizes from u64::MAX minus five through u64::MAX with an unrestricted device limit. Exactly 2^64 minus four fits. |
| M6 | Block rows and layers each equal 2^31 with four samples. The product wraps to zero. Adjacent heights exercise nonzero products. |
| M9 | Three complete strides including the first attribute, plus the same slice one byte short. |
| D1 | Private Rust draws reach each of 40 through 44 for samples, absent pipeline, short binding, unsupported filtering and misalignment. |
| D2 | A nonzero instance start with and without BaseInstance distinguishes 46. |
| D3 | An indexed draw without an index buffer returns 48. |
| D4 | The vertex end equals the held count on a valid draw. One more vertex produces 51. |
| M1, M4, M7, M8, M10–M13 | Existing binding, mip, shader, viewport, minimum, name, interface and snapshot cases still refuse these edits. |

The full draw sweep split the source at line boundaries into nine
nonoverlapping batches with 39, 40, 38, 39, 37, 37, 30, 24 and 33
faults. The driver verifies the batches cover the tool's complete fault
count and rejoins the full source for each test. Each kmutate invocation
uses --fast, --max 40 and --jobs 2. The first draw sweep left 15 survivors.
Additional tests cover sampler identity, individual format bits, minimum
attribute capacity, indexed indirect capability checks and partial slots.
The final sweep refused 310 of 317. The seven equivalences are in
mutation-survivors.tsv.

Other sampled gaps led to cases for counter notifications, equal-length
names, absent shaders, optional fragment stages, exact device limits,
view ID u32::MAX, transfer bounds, pass resets, a truncated dispatch and
an unknown diagnostic. The final ledger includes 597 faults for eight
changed files and 152 retained faults for four unchanged files. Of 749
faults, 737 were refused. Each of the 12 remaining edits has an explanation.

## F3. Growth

The six-word table stays sorted. K searches borrowed rows directly and
moves a suffix only for a new out-of-order key after checking capacity.
The backing store is paged by high ID byte. Frame-local arenas use a
digital search tree with links preserved across replacement. The path
test exercises colliding low bits, high IDs, namespaces and updates.
The destination builder appends unique borrowed rows directly.

At 4,000 rows, 100,000 successful lookups took 12,786,874 ns in K and
6,016,501 ns in Rust. Both gave the same checksum. This averages about
128 ns and 60 ns respectively. See oracle/growth.csv and `./check.sh bench`.
The original review measured 7.12 ms for one K lookup with a different
driver. The current benchmark also checks progress over complete frames
of buffer creation and vertex binding. Insertion into a sorted page can
still take linear time.

## F4. Failure parity and saved evidence

oracle/integrated.py now compares the named failure lists explicitly
before comparing all test name and status pairs. It requires real overlay
calls and no stock calls. The default check verifies the checksum of
evidence.json and compares fresh measurements. It writes observed.json
under the build directory. Only record mode refreshes the committed
evidence. The comparison allows different host and Rust version strings,
Cargo artifact paths and platform-specific availability. Linux still
requires parity between both suites even when stock fails.

## Other review observations

* oracle/history.py uses the complete relevant vectors without the
  historical viewport filter. Each new sweep records source, compiler,
  providers, imported modules, vectors, guards, sweep and history scripts,
  source assembly, C driver, generated dispatch and individual edits.
  snapshot, property, stream and image retain their earlier pin and
  results. Script hashes for these four are a migration baseline. Their
  original commands did not record those hashes.
* Two distinct seeds now drive one million names each. The oracle checks
  refusal text and code as well as acceptance. The other four generators
  run one million inputs each.
* Layout counts, minimum reduction, long names, table storage, registry
  lookup, presentation, dispatch and SPIR-V now have bounded windows.
  The tests force continuations with small pages and check arithmetic
  at the integer boundaries. They do not allocate multi-gigabyte inputs.
  Selection still collects nested non-name reflection and vertex arrays
  into one aggregate loan. The checked shared view, total serialized
  length and error ordering remain limitations of the partial row.
* The only linked base file, radix.lsrk, matches snapshot 007 byte for
  byte. No stale admission copy appears in STALE-BASE.tsv. The unlinked
  manifest text file belongs to the parent owner. See NOTES.md.
* The default shared inventory rejects separate worker owners.
  `./check.sh joined manifests` builds the declared manifests in scratch
  and adds the admission owner. Native and Wasm32 replay all 4,077
  vectors. The ordinary shared join remains blocked until the lead
  reconciles its inventory with PLAN.md.
