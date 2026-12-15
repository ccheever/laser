# Source lowering

## Friction

A call to the compiler with `--version` prints
`error: unknown subcommand `--version``. Record the lane compiler pin
and hash the actual executable. A version command exposing the commit
would make the pin verifiable from the executable alone.

## Friction with large condition chains

On 378c10b8, the request renderer as committed in 6cd8f921e plus the
base 005 number, pull, json and Plan source imports printed
`Lean certify gate failed on \`sources\` (1050 residual site(s)): function 227 failed Lean cutpoint check`.
`laser verify sources.lsrk --lean` identified cl_sources_request_message.
The original Rust is fetches.rs check and paging. The failing shape was
a loop over parameter names and 38 sequential early-return branches.
I moved the loop to cl_sources_names_text and used four bounded groups
of branches. The split passed the native gate. I would prefer a single
dispatch with a diagnostic pointing to the first failed condition.

## Friction with loops inside dispatch

On compiler 2f0700f0 the large packet dispatcher and the request
comparison in oracle/replay.lsrk at e2c941391 failed the Wasm gate.
The earlier native test build of the same suite passed. The host Rust
case is the success and refusal branches of fetches.rs check, with
request header iteration. The failing loops have small independent
bodies. This is the form I wanted to keep inside the parent function.

```lsrk
for i in 0..<count:
  let p=row[16+i]*16
  n=cl_sources_z(edit msg: msg.as_mut_slice(), pos: n, s: data.tail(lines[p+5]).take(lines[p+6]))
  n=cl_sources_z(edit msg: msg.as_mut_slice(), pos: n, s: data.tail(lines[p+8]).take(lines[p+9]))
```

The loop alone passes. The smallest version I have confirmed to fail
is the second replay in scratch/target/sources-check before extracting
the header and stage loops. I kept its input as scratch/failed_wasm.lsrk.
From the lane root the reproducer is
`cd scratch && "$LASER" build failed_wasm.lsrk --target=wasm32 --release --lean`
with the same export list as oracle/check.py. The log with the original
source name begins as follows.

```
error: wasm32 Lean certify gate failed (2064/4140 sites Lean-certified)
wasm.cl_sources_packet (function 268), declared on K line 6797: Lean cutpoint check failed. Function not proved. See loops on K lines 6811, 6892.
wasm.cl_sources_compare_request (function 273), declared on K line 6969: Lean cutpoint check failed. Function not proved. See the loop on K line 6981.
```

I separated the header loop and stage loop into small K functions,
moved the keep case to a helper and unrolled the two-field length sum.
The new Wasm build passed. A diagnostic distinguishing a resource
limit from a failed obligation would help. The earlier module
selection function also needed separate direct-use and conflict loops.
There is no outstanding compiler request preventing this port.

## Friction with writable slices

```lsrk
fn visit(edit seen, frames, bad: Slice[u32]) -> u32:
  if frames.len==0: return 0
  frames[0]=1
  return frames[0]
```

The launch walk in resource_args.rs required three writable columns.
The compiler emitted `[LSR1003] cannot .set(...) on read-only in Slice`
for writes through the second and third columns. I spelled each
`edit` and slice type explicitly. I would like a grouped parameter list
to either propagate edit or flag ambiguity at the signature.
