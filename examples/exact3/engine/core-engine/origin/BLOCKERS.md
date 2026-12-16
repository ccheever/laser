# Origin group

## Remaining source rows on 3214567e49a7

Each count is the size of the Rust file whose completion is blocked.
Some of the work in each file already runs in K. The counts do not
estimate the size of the remaining algorithm. For each of the following
three examples run this from the group directory, setting file to the
indicated path.

```sh
"$LASER" build "$file" --lean --release --target=wasm32 -o "$TMPDIR/min.wasm"
```

### origin_hooks.rs, 716 lines

A retained host callback needs a way to register and invoke a runtime
operation with captured state across engine calls. The simplest exported
sampler in `repro/origin_hooks.lsrk` fails before capture or storage.

```
[LSR0105] function parameters require a private function. Export a wrapper with a concrete target
```

A closed visitor works. The traversal selects one of two named private
operations and allocates its stack and visited set locally. The live
FnMut clock and the session ActionHook are open to caller implementations.
The shared CeEngine and CeTurnStore now hold the shell and turn grants.
Rust retains the callbacks, the contiguous exact_engine_api::Turn values,
the session, typed events and the reader epoch. The one-shot fallback uses a request and response.

### terminal_companion.rs, 684 lines

A typed scene snapshot needs to retain its text across publication to
the terminal host. `repro/terminal_companion.lsrk` tries a public row
with one text slice.

```
repro/terminal_companion.lsrk: K line 2: public record fields require a fixed-width integer, float, bool or shared record
```

CeEngine now controls the reader and queue loans. K can publish
numeric spans in a caller buffer. The catalogue already
does this, including ordering, deduplication and copying UTF-8 bytes.
Without a shared owner for that buffer and the scene columns, Rust
must still lend the reader and materialize the returned String and
BTreeMap values. The reproducer isolates the proposed borrow form.
An equivalent shared provider with explicit epoch retention could
also solve this ownership boundary.

### terminal_reload.rs, 150 lines

A live sibling session needs a loan valid across the build, boot and
projection calls. `repro/terminal_reload.lsrk` reduces that loan to a
single candidate in a portable mutable arena.

```
error: terminal_reload.stage: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
```

A native owner alone does not provide the portable engine interface.
CeOriginReload carries the phase and candidate indices. Shared shell
operations control publication and release. CeEngineServices selects
work_events but cannot lend a live booted session.
Rust still holds the actual two engines, core-plan carry, boot values
and provider errors. A numeric slot alone cannot implement build_shell,
extract_terminal_carry or boot_terminal_with_carry. See NOTES.md for
the provider requests. These examples document limits of the attempted
interfaces. Other designs may work.

## Friction

* I tried to lend an arena of u64 keys as a mutable slice. Running
  `laser check repro/arena_word.lsrk` gives
  LSR0107 at line 4 for the unknown Arena method `as_mut_slice`.
  I now use push, at and pop, with a separate caller output slice.
  I wanted a mutable view of the initialized prefix.
* I tried take on a record slice for an empty queue probe and got
  LSR0107. The K test now searches for an absent key, and the engine
  probe supplies a real empty slice. A record slice window would let
  the K test use a zero-length prefix directly.
* A joined borrowed journal arena export triggered the same Wasm
  boundary as the reload example. The join keeps these helpers private
  and exports the numeric ce_turn_suffix result. An internal cross-file
  function should remain callable without exporting its arena to the host.

## Stock contract

`cargo test --offline --locked -p exact-core-engine --test contract`
on the unchanged fa6a2bcc fixture exits 101.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The fixture belongs to core-link. Fixing or skipping it in the adapter
would change the oracle. Rung 3 requires a passing full suite.

## Additional friction from the adapter and join

* K takes a CeEngine record by value. For `ce_session`, `ce_is_open`
  and `ce_plan` the generated Rust ABI reported
  `error[E0308]: mismatched types` and
  `expected &CeEngine, found CeEngine`. I used
  `k::ce_session(&self.origin_shell())`. I wanted the same call form
  for large and small record arguments. The generated signature is
  authoritative.
* Carried TabIndex and AccessibilityBusy column access first gave
  `error[E0515]: cannot return value referencing function parameter s`.
  Keeping the columns in a local variable lets the bridge pass the
  discriminant and value separately to K. A K-owned column reader
  would make this temporary Rust borrow unnecessary.
* Combining all groups failed with
  `ValueError: PLAN_HAPTIC_KINDS declared in data/support/haptic.lsrk and origin/vendor/plan/sources.lsrk`.
  I selected the source predicate and its dependencies verbatim into
  support/sources.lsrk. I wanted to import just plan_host_owned_source
  into the joined library without exposing unrelated private constants.
  The initial 189-input combined check then passed.

## Integration history

At 03cc742837 the full manifest stopped at the following duplicate name.

```
ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk
```

The lead now renames only the private snapshot owner during assembly.
The earlier workaround of selecting only the 13 transitive dependencies
is no longer needed.

The two new engine probes share the process generation allocator with
the harvest fixture. In a concurrent run the first generation changed
from 14 to 15. Running the supplemental test target with one test
thread keeps generation allocation deterministic. All three tests
still execute. The stored trace is unchanged.

## Audit follow-up

The original stock and adapted contract still stop at the core-link
fixture. The runner now also uses the repository emitter on the same
state.contract input, tests the regenerated fixture separately and
restores the original bytes in a finally block.

### Friction

* The exact empty mounted reader cannot be declared with
  `FixedArray[CeOriginMount,0]`. K reported LSR0102, requiring a positive
  length. A record slice also lacks take and tail (LSR0107). I wanted
  an empty fixed record loan. Native and Wasm ABI probes supply length
  zero directly. The three-arm test also covers two stale roots over
  one row.
* `rows[at].head=i+1` was refused with "use a simple index and bind
  the new field value before assignment". I bound n before assigning
  the bucket head. This lets K build the parent index in place and
  removes the two geometry arenas.
* The command path in the generated Rust binding differs between the
  ordinary and traced builds. The comparison excludes just the command
  comment and checks all other lines.
