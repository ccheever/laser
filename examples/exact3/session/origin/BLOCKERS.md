# Session origin

## Friction

An inner component-copy loop under a while failed the Lean cutpoint
check in ses_origin_path. The original had a guard
`if i-begin>dst.len-n: return -1` followed by
`for j in begin..<i:` with `dst[n]=path[j]` and `n+=1`.
The diagnostic included `cannot prove -dst.len + n <= 0` and
`site #30 (neg_overflow) revoked because a loop/branch cutpoint in
ses_origin_path failed`. A single forward pass with a pending separator
now builds. A directly verified component copy would simplify this.

Splitting carriers/startup.lsrk from its group yielded
`carriers.lsrk: K line 1: [LSR0202] unused import SesCapability from
module types (Go/Roc hygiene rule)`. The isolated build now copies only
the carrier engine selector from the verified startup fragment.

## Captured application and observer callbacks

The public start_observed_module_collection in session/src/origin/observed.rs
takes O where O implements FnOnce(Result<usize, String>) + Send + 'static.
The running Door retains it across launch, publication and shutdown. Rust
also moves the captured module factory into the app thread.

The missing capability holds the 66-line observed.rs row at partial.
The following reduction lives in repro/callback.lsrk.

```lsrk
pub record SesOriginCallback:
	callback: fn(result: u32) -> bool
```

Running `$LASER check repro/callback.lsrk` on 3214567e gave

```
repro/callback.lsrk: K line 2: expected one typed field per line
```

K allows a named function as a call argument. This use needs a retained,
captured, sendable one-shot callback. Keep the actual registered payload
in the host. K takes the token before the handler can reenter. A K record owns
the token from preparation through transfer into the door. The host
retains the generated record while the worker runs. There is no new shared ABI.
The startup policy already runs in K.

## Typed dependencies

The callback that creates Opened takes a compiled collection and a
selection. It returns a Collecting with borrowable engine and provenance
views, typed capabilities and an exact_partition_writer Worker. The
engine/origin README still assigns live core operations, typed replies
and source conversion to Rust. A portable implementation of the
Contract collection compiler, live engine, partition store and resident
launch as one callable graph is missing. A handle can transport a
resource without replacing its implementation. Leave those delegates
explicit in the mixed build.

## Unfiltered session tests

Reproduce with `./check.sh` on Darwin in the pinned environment.
The suite builds exact-cli before the tests. Its runner uses
sandbox-exec to restrict writes to the lane. The reference itself
constructs absolute /tmp/exs-* paths in session/tests/support/mod.rs,
session/tests/leases.rs and session/src/state_tests.rs. TMPDIR only
redirects tempfile callers. The unmodified suite needs permission to
create those directories outside this lane. The control failed 195
tests. The first linked run failed the same 195 names. The full lists
and failure output are in evidence.json.

```text
session/tests/support/mod.rs:42:39:
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
session/tests/leases.rs:21:74:
called `Result::unwrap()` on an `Err` value: "cannot inspect lease holder: Operation not permitted (os error 1); restore ps"
```

The same runner fails a direct lease-holder inspection. After the
suite has written guard.sb, run the command below.

```sh
/usr/bin/sandbox-exec -f "$CARGO_TARGET_DIR/ses_origin/guard.sb" /bin/ps -p $$ -o pid=
```

```text
sandbox-exec: execvp() of '/bin/ps' failed: Operation not permitted
```

The runner remains enabled. Removing it would permit out-of-lane
writes. Host-engine passed all 14 tests under the same restrictions.

## JavaScript dependent

The additional exact-engine-js-carrier control passed 9 and failed 45.
The affected paths include auth/door/tests/support/mod.rs line 104
with PermissionDenied, missing TypeScript tools, runtime deadlines
and the absent workspace runner. Examples from the logs follow.

```text
missing bin/esbuild under $HOME/.cache/exact/ts-tools/esbuild-0.28.2-tsc-7.0.2
$SCRATCH/target/ses_origin/tree/engine/js-carrier/../../runner: No such file or directory (os error 2)
the build over its deadline was not refused
Refused { code: Missed, message: "not within the bound; last seen: [\"\"]" }
```

The last error occurs at module_only.rs line 42 before the writer
symbol check. Its assertion is still enabled. No new packages or
runtimes were installed. The separate observer probe registers an
in-process module. It does not establish JavaScript compatibility.

## Closed test replayed separately

In origin_tests/closed.rs the case
each_way_an_edit_went_unsaved_has_its_sentence creates synthetic Ended
values and invokes cli::not_saved directly. Both Rust programs passed.
No origin function ran. The commands group owns the CLI formatter and
there was no commands provider in this checkout. The remaining 18
cases in the file did reach the group, including its failing child.
The five CLI inputs now have a separate K replay. The native trace
still reports the original caller accurately.

## Repository check under load

The first npm run check passed the budget scan and timed out during
the remaining checks. The relevant output was

```text
caps tests: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.09s.
```

All four parts subsequently passed separately. The full retry passed
in 22.80 seconds. The integration diff
also reports `vendor/session/startup.lsrk:137: new blank line at EOF.`
The byte is present in the carrier provider, which must remain identical.

## Update 7 and retained data in origin.rs

The remaining ownership blocker for session/src/origin.rs affects
one 1,064-line row. This is the file size held at partial, not a
count of lines still executing in Rust. The required capability is
a moveable, retained K owner for the prepared collection, from
validation through a later engine opening on the session thread.
The smallest payload is its Unix data path. The full value also
retains the compiled plan, manifest identity and writer.

Run `$LASER check repro/retained.lsrk` with compiler 3214567e.

```text
repro/retained.lsrk: K line 3: public record fields require a fixed-width integer, float, bool or shared record
```

A borrowed slice would need an owning allocation that survives the
return. The local row and arena forms end at the call. A native
owner cannot currently include the executable provider graph used
by this group. Rust holds the live payloads and the filesystem and
worker operations. K now owns the walk state, the projected JSON
fields, the choice of a launch failure and the parsed identity result.
The additional shared handoff request is in NOTES.md.

The original one-loan reader failed at a length of 2^32 with
`called Result::unwrap() on an Err value: OverflowTrap`. The adapter
now pages manifests and IDs through K. It still reads the file into
a Rust String and allocates decoded output. Arbitrary unrelated OS
paths and other diagnostic fields are still single loans.

## Stock build isolation

During this update an unfiltered stock run found a stale libtest
artifact from a private probe. It counted 248 passes and 196 failures.
The extra result was

```text
---- origin::ses_origin_oracle::vectors stdout ----
called `Result::unwrap()` on an `Err` value: NotPresent
```

The scratch copy preserved old mtimes. Force new timestamps on the
restored module roots and reject a suite log containing the private
oracle. No test is removed from the suite or its result set.

### Lean site comparison on 3214567e

The earlier origin library approved 108 of 132 sites. Rebuilding
the previous commit in scratch with the same compiler reproduced
those counts. The changed library approves 107 of 134. Inspect
`$LASER verify origin.lsrk --lean --explain --json` after staging.
The seven guarded key comparisons are still checked, five in
ses_origin_field and two in ses_origin_range. The flat host array
accesses have gone away. Three new sites remain checked in this
version of the group module.

* Site 125, directory.lsrk, ses_origin_directory, normalized.take.
  `field \`walk.length\` has no tracked scalar value at this read`
* Site 129, reading.lsrk, ses_origin_read, the negated JSON error.
  `cannot prove n >= -9223372036854775807`
* Site 132, reading.lsrk, ses_origin_read, buf.take.
  `cannot prove -buf.len + count <= 0`

The manifest decoder returns a nonnegative size bounded by its output
or a small negative code. That range does not cross the call in
Lean's proof. Neither this difference nor the retired array accesses
show a lost proof on identical source.

## Session join at aa4e82d684

The 16 groups that have sources.order passed the shared record
exercise. The standard joined library failed native verification.
The archived diagnostics from session.lsrk include

```text
LSR0102 duplicate function `ses_host_complete`
LSR0202 unused import `st_declared` from module `board` (Go/Roc hygiene rule)
LSR0203 local function `st_declared` shadows an imported function
```

The duplicates belong to host_edits and hosting, and to archive
and inspect. The lead has since added name resolution for those cases.
No other group's code was edited.
A separate join omitted hosting and inspect and built the other
14 groups on both targets. Those results are in git history.

## Lean counts after observer transfer

On the same compiler, verifying the staged origin.lsrk from 3d7552ab28
approved 107 of 134 sites. The new build approved 105 of 132. The two
former slot[0] operations in observed.lsrk, ses_origin_observe, lines
6 and 7, were a read and a write. A field now replaces both indexing
operations. The residual list has the same 27 pairs of function and site kind
in order, with unchanged reasons, details and hints. Only positions
and site numbers differ. The three residual sites above are now 123,
127 and 130. The 14-group build likewise moved from 4,568 to 4,566
approved with 2,943 residual on each target.

## Session join at 31a620780c

The 17-group run passes all 49 record checks. It then stops in
checks/oracle/stage.py at the provider byte comparison with
`vendor/contract/syntax/members/test_steps.lsrk`. The upstream file
has a new cs_failure_fragment. Omitting checks exposes a second
comparison failure for editing's `vendor/forma/edit/packet.lsrk`.
Omitting both gives the following native verification error.

```text
session.lsrk: K line 14339: shared type `SesHostOffer` conflicts with a declaration in session.lsrk
```

The declarations are in host_edits/style.lsrk and hosting/operations.lsrk.
The required carriers, transport and origin modules together build on
both targets. See oracle/joined-all.json and oracle/joined.json for
the full failure and the dependency build respectively.

## Audit regressions and current proof counts

The updated native and Wasm origin checks approve 145 of 234
sites each, with 89 remaining checked at runtime. The earlier
105 of 132 applied to the pre-audit scanner and providers.
The dependency join now contains three groups, so its totals
cannot be compared directly to the earlier fourteen-group build.

The first full audit run stopped at generate.rs on an input
ending immediately after the exponent marker.

```text
left: "invalid number at line 1 column 41"
right: "EOF while parsing a value at line 1 column 41"
```

The focused replay failed on the same prefix. During that red
test the sweep refused to seed a file.

```text
kmutate: the command does not pass on the unchanged copy (exit 1 after 12 s); nothing was seeded
AssertionError: reading
```

The final-page rule now handles EOF after a minus sign, decimal
point, exponent marker or exponent sign. The original prefix and
its neighboring cases are in test_ses_origin_paged_errors. The
repaired paged generator and portable replay pass.
