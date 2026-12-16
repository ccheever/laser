# Independent audit response

The group owns three Rust paths. The production file remains partial at
rung 1. The two test files have input replays at rung 0. No claim depends
on a failed stock test counting as a pass.

## Second audit

### F1. Replacement accounting

[The two store probes](oracle/audit_scripts.lsrk) replace the one-byte
script in `fxfyyy` with three bytes and reverse it in `fyyyfx`. With
two submissions and comparison disabled, the expected work triples are
(1, 3, 3) and (1, 1, 1). The probes check the count, live bytes and
stored bytes. Both python3 -B oracle/fast.py scripts and ./check.sh
replay include them. The [local negative check](oracle/faults.py)
requires both test names when N7 subtracts the incoming length.

### F2. Range module

The original range fast build stopped at LSR0102 because base_validate
was supplied by an unrelated import. [range.lsrk](range.lsrk) now
imports the validator. The repaired fast command passed the unchanged
copy, refused 39 mutations and passed one to replay, which rejected it.

### F3. Joined build

The [group check](oracle/group.py) resolves embed, edits, publication
and design with the lead's assembler. See group_build in the
[evidence](evidence.json) for both target reports, exact source hashes,
exports, embed bytes and calls. The auditor's 8,159 approvals preceded
the extracted style suffix guard and its boundary test. The current
native64 and wasm32 builds each record 8,161 approvals and 4,573
runtime checks. The embed ran 189 calls in 1,061,933 bytes. The
webjoined.lsrk digest starts with 08e6bcdb04ac.

### F4. Consuming the native answer

[The challenge](oracle/challenge.py) exercises the installed adapter.
A test-only generated binding logs the call after a successful return
and changes one operation's return when requested. Each selected Cargo
test must first pass on its real answer. The same test must then fail
when the named return changes. Each operation has a recorded binary and
case. Different call sites for the same operation share the challenge.
Site traces and a post-run inventory check remain separate.

The links reached 14 of 14 broad, 23 of 23 Forma and 37 of 37 owner
sites. They rejected return changes for 13, 20 and 30 operations,
covering all 38 distinct operations in the combined inventory. Two
import checks share a single loop over bounded byte chunks. This
accounts for one fewer call site in each extended link.

For a second negative control the harness splices the pinned Rust decision
into pair_color after calling K. The ordinary paired-sheet case passed
with that change. With the K decision changed to a refusal the original
adapter propagated it, while the modified adapter returned success. The
[Cargo failure](oracle/failures/probe-discarded.txt) identifies the
discarded return. The native trace includes the call. This check runs
before fingerprint verification. The scratch copy is restored afterward.

### F5. Storage limits and JSON

Generated owner methods bound individual lengths at i32::MAX. The bridge
keeps each loan smaller and passes fields in parts. [Scripts](oracle/adapter/pages.rs)
migrate to independent K tables, [imports](oracle/adapter/imports.rs)
preserve Unix path spelling and stable reads, and
[styles](oracle/adapter/styles.rs) use K to evaluate the summary of
cross-page differences. [Edit tables](oracle/adapter/table.rs) count the
input before packing it. Oversize fields fill a K envelope from bounded
K results. Diagnostic names follow the same UTF-8 boundary rule. No
individual arena or reader cursor was widened.

Rust maintains page directories, assembles results, compares across
pages and aggregates work. Small injected limits exercise migration,
repeated replacement, clones, errors, split Unicode and quoted names.
The tests never allocated a 4 GiB object. The regular dial range rewrite
still needs a contiguous source and result in the portable u32 ABI.
The native owner still cannot return a borrowed slice. These limits and
the remaining integration work keep the source row partial.

The adapter now uses float tag 11 for exact quarter steps in [−1, 1],
including negative zero. The value probe checks ordinary and paged
typed inputs, original float bits and deep structure. Other typed
floats, nulls and subtrees at depth 120 remain Rust leaves. The
[payload survivor](mutation-survivors.tsv) compares two offsets
computed by the same escape grammar. It remains classified by inspection.

### Current-pin sweep and clean checkout

[The manifest](oracle/mutations/inputs.json) now covers all 13
implementations at 3214567e. The eight old-pin files and scripts and
range were sampled again. Lookup, storage and payload retained their
verified current-pin receipts. Of 520 sampled changes, 519 were refused
and one is the equivalent JSON change above. The first samples also
identified missing checks for fresh revisions, dot-prefixed path
components, exact import room, style row and byte budgets, unknown
style tags, dump dimensions, partially paired sheets, verdict loans
and overlapping diagnostic codes. The focused tests now cover those
branches.

[Development failures and rerun output](oracle/failures/audit-repairs.txt)
are retained separately. During development the replay rejected an incorrect one-byte arena
budget for a 12-byte style row. No faults were counted against that
baseline. The corrected test permits the first row and denies a second.
The clean Rust vector harness also exposed a missing script page include.
The local fault injector initially matched both byte-subtraction sites.
It now targets only the portable branch. On the corrected sparse
checkout the release build succeeded without RUST_TREE, all 292 tests
passed on four arms, and the five named negative controls failed as
expected. Both base directories matched snapshot 007 byte for byte.

## First audit record

The following sections describe the earlier revision and its counts.
Use the second audit and REPORT.md for current results.

### F1 and F2. Byte positions and guard coverage

I committed the failing position cases before changing range.lsrk. On
3214567e, 257 of 259 tests passed in the first replay. Pilot, O3 and the
sanitized native arm all failed both zero-coordinate tests. In particular,
line 2, column 0 of `µ\n4px\n` starts at the preceding newline. With old
text `\n4px` the answer is `µ\n4px in 0px..24px\n`.

The scan now consumes the full source on wrapped line zero. It subtracts
one from the byte offset *after* adding the column. An underflow at byte
zero has no matching range. The normal K export models optimized Rust.
The host asks the mode export to report underflow after earlier refusals
and performs the overflowing subtraction using its own build settings.
Only a wrapping build resumes the insertion. A panicking call has not
written to the output.

- [Fixed cases](oracle/audit_range.lsrk) cover empty old text exactly at
  the end and just beyond it, a UTF-8 lead byte and a continuation byte,
  zero and maximum coordinates, refusal order and negative unitless
  lengths. [Lookup cases](oracle/audit_lookup.lsrk) use a nonempty fifth
  script part and both incoming and installed policy 2.
- [Fault replay](oracle/faults.py) requires each of M3, M11, M8 and M10b
  to fail its named test. Compilation failure earns no credit here.
- [Position comparison](oracle/positions.rs) runs both function bodies,
  including the native error renderer. It compares full text, return kind
  and panic payload. It crosses overflow checks with debug assertions.
  Each build compared 1,000,072 inputs. With wrapping arithmetic 26,625
  succeeded and 973,447 were refused. Checked arithmetic gave 22,456
  successes, 967,751 refusals and 9,865 panics. Neither result depended
  on debug assertions. No difference remained.

### F3 and F4. Storage and scaling

The reviewer measured 66 and 514 MiB of extra peak RSS for 64 and 512
replacements of a one-MiB script, against 3 and 6 MiB in Rust. The old
owner retained every version. At 2,000, 8,000 and 32,000 distinct names
the reviewer measured 33, 401 and 6,619 ms in K against 0, 1 and 6 ms
in Rust. These were real memory and lookup debts in the audited version.

The new native log overwrites the same slot. Size changes move the
suffix and adjust row offsets. It retains the peak live allocation.
A cumulative history over 4 GiB no longer exhausts a one-key log.
The largest *simultaneously live* table still has a u32 address space.
The generated native owner rejects individual loans above i32::MAX.
No multi-GiB stress run or full input-size parity is claimed.

The native log and portable batch now index names with open addressing.
They compare the complete name at each occupied slot and preserve the
last version of a repeated file. [K tests](oracle/audit_routes.lsrk)
cover exact storage use, overlapping moves, an empty leading row, growth
and both comparison modes. The independent stream comparison checks
work counters, copy-on-write and table equality against Rust. The
[scaling driver](oracle/scaling.rs) repeats the two audit workloads under
`./check.sh routes`. Costs remain for reallocation, shifting a middle row
and adversarial hash collisions. The separate streaming adapter still
walks its borrowed packed log on each lookup. Keep shipping Rust.

### F5. Joined evidence

`./check.sh joined` calls the lead's assembler for embed, edits, publication
and design. The group_build record comes from that build, including the
input digest, exports, embed checks and Lean counts. The standalone
binding reports the compiler revision and the harness checks it against
K_PIN. The replay requires a complete version-2 report with the expected
test names. The base refresh compares the vendored bytes to published
snapshots. The build mode needs no Exact3 Rust tree.

### F6. Variable needle

[Reproducer](repro/eq_at.lsrk) and [arm results](repro/eq_at.json)
reconstruct the seven cases described in the audit. Run
`"$LASER" test repro/eq_at.lsrk --json`. Six cases pass on all arms.
For the final overrun both native arms return false and Pilot traps
on `slice.take(2) out of bounds (len=1)` at 3214567e. This compiler
failure remains open. Production sites establish the lengths before
calling eq_at. The separate probe is intentionally outside the passing
port replay.

### F7. Calls and return values

[Inventory](oracle/entries.json) distinguishes individual calls even
when two paths share one K symbol. The harness checks the staged sources
against this reviewed inventory before Cargo. Both removing the decision
in edit_tokens and calling it while substituting an independent result
change that check. [Trace hooks](oracle/witness.py) record the actual
adapter location after the native invocation in test-only bindings.
Each thread records its first visit to each site. Separate scratch
probes cover calls outside the original tests. The table builder, payload
writer, event reader and both token edit decision sites must all be
observed in each linked configuration.
The checks retain the one original negative Cargo test and compare the
full web and dependent results to full stock runs by name and count.

[Return controls](oracle/controls.py) build one variant per distinct
entry. Each variant still calls K but returns the Rust fixture answer at
one entry. All ordinary answers must agree. A second run changes the
successful return at the native binding. Only the entry that discarded
that value may fail the challenge. The standalone checks exercise all 38
entries including native owner methods. These small builds and the
Cargo call traces are separate evidence. The check does not rebuild
the whole web crate 38 times. Host allocations, Arc identity, file and
compiler calls, publication and serde conversions remain Rust work.

### Mutation sample provenance

The current run samples the changed K files only. Each new sample
runs the committed replay on an unchanged copy before any injection.
The optional fast stage selects a subset of the same K tests. Each
accepted fault then runs the entire three-arm replay.

The historical manifest at revision 827a13850c preserved the
original input and output hashes from e356060ea9 for eight unchanged
files. These 80 observations belong to compiler 335a4d45. They earn
no current-compiler credit. The new manifest also fingerprints the
pin, vendored bytes, staging code, test inputs and results to detect
changes on the next run. The staging and report readers changed since
the earlier sample. The K files, their original test inputs, the
vendored bytes and the sampled fault logs for those eight are unchanged.

### Capacity and collision follow-up

AB and A have the same first bucket in an eight-slot table. Their
names differ in length, so a prefix comparison must keep two rows.
Shortening the first script by one byte moves the next six bytes to
the left. Copying in reverse corrupts that row. Both cases are covered
in [the owner tests](oracle/audit_storage.lsrk).

The [capacity probe](oracle/capacity.py) also takes the actual guard
and return at each insertion site, together with the shared helper.
It substitutes scalar lengths for physical allocations. The replacement
and verdict paths must accept a live size of 2^32 − 1 and reject the
next byte. These checks can distinguish removing the guard in one
caller even if the shared helper still works. They do not establish
successful physical allocation near the address limit.
