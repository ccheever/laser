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
module types (Go/Roc hygiene rule)`. Remove that one import in
scratch. A grouped provider export would avoid this adjustment.

## Captured application and observer callbacks

The public start_observed_module_collection in session/src/origin/observed.rs
takes O where O implements FnOnce(Result<usize, String>) + Send + 'static.
The running Door retains it across launch, publication and shutdown. Rust
also moves the captured module factory into the app thread.

A reduction for a stored function in callback.lsrk follows.

```lsrk
pub record SesOriginCallback:
	callback: fn(result: u32) -> bool
```

Running `$LASER check callback.lsrk` on 3214567e gave

```
callback.lsrk: K line 2: expected one typed field per line
```

K allows a named function as a call argument. This use needs a retained,
captured, sendable one-shot callback. Keep the actual registered payload
in the host. K takes the token before the handler can reenter. The token
is a local word borrowed from the door. There is no new shared ABI.
This is a representation limit, not a claim that all launch policy
requires Rust.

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

## One test with no group call

In origin_tests/closed.rs the case
each_way_an_edit_went_unsaved_has_its_sentence creates synthetic Ended
values and invokes cli::not_saved directly. Both Rust programs passed.
No origin function ran. The commands group owns the CLI formatter and
there was no commands provider in this checkout. The remaining 18
cases in the file did reach the group, including its failing child.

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
