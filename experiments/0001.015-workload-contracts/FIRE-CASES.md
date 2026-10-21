<a id="illustrative-fire-cases-for-the-experiment"></a>

# Illustrative Laser cases for the experiment

[inferred] Every Laser fragment below is **unexecuted, illustrative pseudocode**.
Helper APIs, enums, state types, and signatures are hypothetical. Laser has no
compiler; no rejection, runtime behavior, or persistence guarantee was tested
in Laser. The [report](REPORT.md) describes the actual C++/Python observations.
These mappings interpret existing Draft rules and do not amend the memory model.

[inferred] Classification means: **static rejection** follows a named existing
Draft ownership/view rule; **runtime error** is an existing closed/access/
cancellation outcome; **trusted adapter/library invariant** requires correct
implementation behind an interface; **oracle obligation today** has no existing
general static or runtime enforcement rule. A semantic invariant is not a
claim that the type system rejects its arbitrary incorrect implementation.

[inferred] These labels describe current obligations, **not a decision about
the future enforcement layer**. Before choosing that layer, test both a correct
caller and an attempted misuse through the supported public interface. A
private constructor or opaque publication object may prevent public misuse
without proving its privileged implementation correct. The following are
boundary questions for those trials, not executed Laser results:

| Variant | Who can author the bad step in this sketch? | Public-interface question |
|---|---|---|
| `accept_before_pause_control` | Low-level callback/adapter author | Does ordinary application code ever decide both acceptance and pause, or only receive accepted bytes? |
| `close_frees_reuses` | Adapter owner; moved lease should exclude the public caller | Can a submitted lease still be released/reused through any supported alias? |
| `late_application_delivery` | Dispatcher/adapter holding the application callback | Does close detach the closure and captures, beyond merely gating invocation? |
| `missing_generation` | Event dispatcher; application if raw slot events escape | Can callers fabricate or misapply an event to a replacement registration? |
| `ignore_retained_budget` | Admission implementation | Can a public path bypass the reservation or undercount closed flights? |
| `omit-negative-dependencies` | Query/cache implementation | Must callers supply complete read sets manually, or can the supported input-access API capture them? |
| `accept-stale-completion` | Ordinary application assignment unless state is encapsulated | Can callers install an answer without conditional publication authority? |
| `publish-cancelled-prefix` | Query code with mutable memo access | Can incomplete staging be inserted into the public answer cache? |
| `omit-generator-identity` | Build/query cache-key author | Can a caller construct a valid key without producer/configuration/input identity? |
| `missing_object_flush` | Storage adapter/protocol implementation | Can public publication bypass the required object transition? |
| `early_ack` | Storage protocol; any caller if outcome constructors are public | Can an ordinary caller manufacture a durable acknowledgement? |
| `false_rollback` | Protocol error translation; ordinary return if outcomes are public | Can a caller claim non-publication after the uncertainty boundary? |
| `racy_control` | Publication implementation; any caller with raw root access | Can ordinary callers bypass the serialized conditional-publication API? |

[inferred] For each selected caller, register expressibility, misuse, and cost
falsifiers before the trial, as described in
[the RFC](../../llp/0001.015-cross-workload-contracts.rfc.md#6-product-callers-and-integration-order).
The resulting evidence may favor encapsulation, a runtime guard, a language
rule, or a deliberately privileged adapter. The current classification does
not close those choices.

## Lifecycle: five exact evidence names

[inferred] Names below identify `curl_cases[].name` or `model_cases[].name` in
[the lifecycle observations](raw/hetzner-1/lifecycle.json).

### `accept_before_pause_control`

```laser
fn write(offered: []u8) -> WriteReply {
  accepted.append(offered); // host will offer these bytes again
  return Pause;
}
```

[inferred] **Oracle obligation today.** The ordinary bytes and enum can be
well typed while the acceptance protocol is wrong. The adapter must implement
the foreign function's acceptance/redelivery convention under
[LLP 0001.004 §5](../../llp/0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi).
No current Laser rule derives byte-stream exactly-once behavior from `Pause`.
The independent payload oracle detects the duplication.

### `close_frees_reuses`

```laser
application.close();
flight.backing.release(); // wrong: host still owns the submitted lease
slots.reuse(flight.slot);
```

[inferred] **Trusted adapter/library invariant:** logical close is not retirement
under [§8.8](../../llp/0001.002-fire-language.spec.md#88-resources) and
[the retained-FFI contract](../../llp/0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi).
A safe submission interface can move an owned lease into its operation owner.
Then a caller trying `submit(own lease); lease.release()` is an expected
**static rejection** under [§§8.1–8.2](../../llp/0001.002-fire-language.spec.md#82-parameter-passing)
(caller no longer owns the moved value). That does not statically establish
that privileged adapter code releases its own backing at the correct host event.

### `late_application_delivery`

```laser
application.close();
on_host_completion(|bytes| saved_application_callback(bytes)); // wrong bypass
```

[inferred] **Trusted adapter/library invariant** for suppression of callbacks
after close, required by [§11](../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation).
A call through a closed resource handle must produce the **runtime error**
`Err(Closed)` under [§8.8](../../llp/0001.002-fire-language.spec.md#88-resources).
An arbitrary saved closure does not acquire that check automatically. The
adapter must gate new application invocation while still processing retirement;
an application invocation already on the stack may finish. It must also detach
the application closure and its captures from operation-owned state at close.
This latter structural requirement exists in §11 but was not measured by the
surrogate's suppression/byte-accounting checks.

### `missing_generation`

```laser
let flight = slots[event.slot];
flight.deliver(event.bytes); // wrong: event.generation was never compared
```

[inferred] **Trusted adapter/library invariant.** Slot and generation integers
can be individually valid while referring to different operations.
[§11](../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation)
requires open-state/generation checking immediately before listener invocation;
[§8.8](../../llp/0001.002-fire-language.spec.md#88-resources) retains completion
metadata until retirement. No existing nominal type makes an omitted comparison
impossible. A correct library refuses the stale event without retiring or
delivering to the replacement flight.

### `ignore_retained_budget`

```laser
let used = flights.filter(|f| f.open).sum(|f| f.bytes);
if used + new_flight.bytes <= 96 { submit(own new_flight); }
// wrong: closed but unretired payload and completion metadata still count
```

[inferred] **Oracle obligation today.** The 96-byte limit is this model's library
policy, not a universal Laser type rule or a libcurl memory bound. Correct
admission counts all retained leases plus metadata, including closed flights.
[§8.7](../../llp/0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe)
requires retention accounting; [§8.8](../../llp/0001.002-fire-language.spec.md#88-resources)
explains why close cannot remove outstanding backing from that accounting.

## Revisions: four exact evidence names

[inferred] Names identify `runs[].variant` in
[the corrected revision observations](raw/hetzner-2/revisions.json).

### `omit-negative-dependencies`

```laser
match snapshot.lookup("future") {
  Some(module) => { reads.record(module); facts.add(module.declarations); }
  None => diagnostics.add(Missing("future")); // wrong: no absent-path read
}
```

[inferred] **Trusted query/cache library invariant:** read tracking includes
negative resolution observations, not only successful reads.
[LLP 0001.003 §4.1](../../llp/0001.003-fire-toolchain.spec.md#41-units-and-keys)
requires complete semantic dependencies. Neither safe memory access nor a
snapshot handle infers the missing dependency for this hand-written algorithm.
Creating `future` must invalidate its prior missing answer; the oracle exposes
the omitted edge.

### `accept-stale-completion`

```laser
let answer = compute(old_snapshot);
latest[root] = answer; // wrong: current generation may have advanced
```

[inferred] **Trusted query/publication library invariant:**
[§2.3](../../llp/0001.003-fire-toolchain.spec.md#23-queries) requires the observed
revision to remain explicit and stale results not masquerade as current.
A publication API can return a stale/refusal outcome, but an arbitrary map
assignment is not currently rejected by a language rule. Compare the expected
generation and install under one serialized publication boundary. Edit/undo
restoring equal values does not authorize an old completion's generation.

### `publish-cancelled-prefix`

```laser
memo[root] = staging.discovered_prefix(); // wrong: not a complete query result
await scope.checkpoint()?;               // may return Err(Cancelled)
```

[inferred] **Runtime cancellation error** at `await` under
[§11](../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation);
**trusted query-library invariant** for keeping partial discovery unpublished.
Cancellation does not undo earlier mutable writes. A correct implementation
keeps an owned staging result local and publishes only after completion and
revision validation; the independent oracle tests completeness. Portable
cancellation must be structured as bounded chunks as illustrated below, rather
than assuming the surrogate's synchronous `Token.check()` is a Laser runtime API.

### `omit-generator-identity`

```laser
let key = Key(output_summary); // wrong: producer/arguments/environment omitted
return memo.get_or_compute(key, | | index(captured_output));
```

[inferred] **Trusted cache-library invariant** under
[§4.1](../../llp/0001.003-fire-toolchain.spec.md#41-units-and-keys): keys cover
generated inputs and their relevant tool/configuration dependencies. Captured
bytes must be the bytes indexed; a later mutation of external storage cannot
change that snapshot. Safe copying can establish byte ownership, but it does
not prove key completeness or capture the producer identity by itself. In this
query producer provenance is observable even when generated declarations match.

## Durability: four exact evidence names

[inferred] Names identify `modeled_power_loss.variants[].variant` or
`concurrency[].variant` in [the durability observations](raw/hetzner-1/durability.json).
All four are **trusted storage-adapter/library invariants** with independent
recovery-oracle obligations. None is an existing automatic static check.
[LLP 0001.014 §2.2](../../llp/0001.014-version-control-workloads.rfc.md#22-durable-publication-errors-and-repository-lifetime)
states the protocol; [resource cleanup](../../llp/0001.002-fire-language.spec.md#88-resources)
never commits, and [FFI assumptions](../../llp/0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi)
remain trusted. No type name proves that hardware honored synchronization.

### `missing_object_flush`

```laser
objects.write(new_object)?;
objects.link_name(new_object.id)?; // wrong: object file sync omitted
publish_root_referencing(new_object.id)?;
```

[inferred] Complete the required data and namespace synchronization before
durable root acknowledgement. An adapter or library omitting a required sync
can still be well typed. Recovery detects incomplete reachable object closure
under the experiment's named finite persistence assumptions.

### `early_ack`

```laser
root.replace(new_manifest)?;
reply(Durable(operation_id)); // wrong: root directory sync not complete
```

[inferred] Atomic visible replacement is not durable acknowledgement. Only the
storage protocol and trusted successful-sync assumptions justify `Durable`.
Hypothetical private state constructors could restrict callers, but no existing
Draft rule statically validates their internal implementation or a device.

### `false_rollback`

```laser
root.replace(new_manifest)?;
match root_directory.sync() {
  Err(error) => return NotPublished(error); // wrong: replacement may survive
  Ok(_) => return Durable(operation_id);
}
```

[inferred] Return `OutcomeUnknown` after an uncertain replacement, then query or
retry the stable operation ID. A typed error does not prove non-publication;
neither cancellation nor scope cleanup supplies rollback. The recovery oracle
finds permitted images where the operation exists despite `NotPublished`.

### `racy_control`

```laser
if root.revision() != expected { return Conflict; }
// another writer can pass the same check here
root.replace(new_manifest)?; // wrong: check and publish have no shared authority
```

[inferred] Conditional publication needs an exclusive/conditional boundary
covering the revision check through publication and its required synchronization.
`inout` on a local value does not exclude a cooperating external process.
The adapter's lock is a storage-library choice; generic ownership is not a
cross-process compare-and-swap implementation.

## The unplanted recursive-closure retention failure

[inferred] The actual failed Python implementation and repair are preserved in
[run 1](raw/hetzner-1/revisions.json) and
[the patch](raw/hetzner-1/revision-retention-fix.patch). This is not a Laser
compiler failure. Distinguish two illustrative representations:

```laser
snapshot.with_view(|view| { jobs.push(| | inspect(view)); });
// escaping borrowed view: expected static rejection, §8.3

let owner = QueryNode.new(snapshot_handle);
owner.next = Some(| | owner.visit(snapshot_handle));
// managed owner -> closure -> owner; the snapshot handle is retained too
owner.next = None; // required explicit edge break at completion/cancellation
```

[inferred] A `#[noescape]` scoped lending callback cannot be retained, returned,
thread-transferred, or suspended with views under
[§8.3](../../llp/0001.002-fire-language.spec.md#83-borrows-are-second-class-the-one-rule).
Capturing a copied frozen snapshot handle or moved owned state is different:
there is no escaping ordinary borrow, so that rule does not reject the managed
cycle. [§8.7](../../llp/0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe)
makes cycles logically live until an explicit edge break and requires orphan
cycle/retained-buffer accounting. Breaking the edge is a **library invariant
and retention-oracle obligation**, not an automatic compiler inference. An
iterative work stack avoids this particular cycle without changing that policy.
Host GC success cannot substitute for the required test or explicit break.

## Portable cancellation shape

[inferred] This sketch is for portable application callers. It does not assign
an execution model to Laser's compiler, query service, or native worker pool.

```laser
async fn discover(snapshot: Frozen<Snapshot>, own work: Work,
                  scope: Handle<Scope>) -> Result<Complete, QueryError> {
  let staging = Staging.new(); // owns facts/IDs; no retained views
  while work.has_more() {
    {
      snapshot.with_view(|view| {
        step_owned_chunk(view, inout work, inout staging, 64, 4096)?;
      })?; // hypothetical #[noescape] callback; all views end here
    }
    await scope.checkpoint()?; // hypothetical awaitable: Err(Cancelled)
  }
  return staging.finish(); // caller still validates revision before publication
}
```

[inferred] Both the number of operations and inspected input bytes per chunk
must be bounded, including high-fanout/large-module work split into resumable
owned cursors. Counts alone do not establish a wall-clock bound. Between chunks,
only owned values/frozen handles survive. A live ordinary view across the
`await` is an expected **static rejection** under
[§8.3](../../llp/0001.002-fire-language.spec.md#83-borrows-are-second-class-the-one-rule);
cooperative cancellation is a **runtime `Err(Cancelled)`** at that await under
[§11](../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation).
This sketches an ordinary portable async library, not synchronous cancellation
delivery, internal unwinding, preemption, or a new fatal-trap recovery mechanism.

## Composition counterexample: reentry during publication

```laser
if answer.generation != state.generation { return Stale; }
foreign.notify(| | state.apply_edit()); // synchronous reentry advances generation
state.latest = answer;                 // wrong: previously checked fact expired
```

[observed] This Laser fragment remains **unexecuted**. The later
[native follow-up](FOLLOWUP-REPORT.md#2-real-synchronous-reentry-during-publication)
executes the corresponding host schedule with actual libcurl callbacks:
check-before-only publication fails, while final revision/open/generation
validation succeeds under a single-threaded, callback-free install contract.
[inferred] No live view is necessary, so memory-safe code can still publish a
stale answer. Existing
[§11 callback rules](../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation)
and [per-function FFI declarations](../../llp/0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi)
permit declared synchronous reentry; the language does not universally prohibit
callbacks. [§8.3 reservations](../../llp/0001.002-fire-language.spec.md#83-borrows-are-second-class-the-one-rule)
would produce a **runtime access conflict** before a conflicting mutation if
the publication holds a corresponding checked reservation and the callback
participates. They do not automatically serialize a revision protocol absent
such access authority.

[inferred] The **library publication invariant** must cover reentry as well as
other writers: compare and install inside a publication authority whose declared
contract excludes conflicting reentrant edits until installation, or perform a
conditional compare/install after the callback with no intervening reentry.
Do not retain a non-reentrant lock and deadlock on the callback. Notify after
installation when the API permits; otherwise specify refusal/revalidation for
this particular function. A callback that must synchronously return a value
cannot silently become a queued notification. The queued-control failure now
has native evidence; a checked Laser caller and a universal solution remain
unestablished.
