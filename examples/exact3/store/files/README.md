# Numbered file interface in K

[Numbered file I/O v1](EXPORTS.md) publishes the request, reply,
refusal and pending I/O row in [shared/io.lsrk](shared/io.lsrk).
Each trait object becomes a request and response exchanged synchronously
with a concrete provider. The host retains actual storage, native names
and I/O. K chooses each request, including the order and stopping point
for publication and retirement. A provider must complete the current
request before asking for the next one.

| Rust | K | Owner |
|---|---|---|
| FileNumber | u32 | provider |
| Refusal NotFound, ShortRead, NoSpace, Host, AccessDenied | SflRefusal with a reason code, SflReply with status and length, validated UTF-8 for the text adapter | provider retains reason during response |
| FileLayer len, read, write, truncate, flush | sfl_len, sfl_read, sfl_write, sfl_truncate, sfl_flush returning SflRequest with file and u64 position or length | caller lends read destination or write source for that request, provider executes |
| FileRequests needed, finished | two borrowed Slice[u32] lists, sfl_needed, sfl_finished | store, host opens or removes between calls |
| FileInventory present, kept | sfl_present copies list, sfl_kept default false or provider override | host inventory, caller owns copy |
| NativeNames Name, Error | opaque u64 tokens | host |
| NativeNames sync_file, rename, sync_parent, unlink | SflAction with operation tag and name tokens | host performs one action and returns first error unchanged |
| publish_name, retire_name | sfl_publish_name, sfl_retire_name and sfl_resume | K owns continuation, stops at first error |

## Calling convention

Use file tags 1 through 5 for len, read, write, truncate and flush.
The file provider supplies buffers matching the request and must return
a complete response or a refusal. A write may leave partial bytes.
sfl_reply rejects malformed UTF-8 with boundary status 6. sfl_equal compares
both the refusal variant and the reason. Use the lengths of the provider
lists to bound sfl_needed and sfl_finished. For names, perform the current
action and pass its completion to sfl_resume until op is zero. A failed
action is terminal, even when the opaque error token is zero.

The no_std adapter retains the host trait signatures. It forwards
refusal equality, default kept, publication and retirement to K. The
dependent is exact-store-faults. The open_law group from exact-store-web
also runs. The Rust test host supplies actual FileLayer and FileRequests
methods. Those dependents do not call the name helpers. A separate Rust test
replays every name trace through the public adapter, checking each
argument, the stopping point and the original error token.

## Using the K interface

For the numbered requests alone, import **shared/io.lsrk**. For the full
provider join **shared/io.lsrk**, **types.lsrk**, **utf8.lsrk** and
**files.lsrk** once each. Remove the prior private request and reply
definitions when refreshing a vendor copy.
For a byte-store consumer also join **../api/store.lsrk** once. The file
provider alone has no dependency on the byte-store API. Supply a concrete
handler of SflRequest returning SflReply, plus inventory and request lists.
For opaque native names, handle each SflAction and return its completion.
interface_test.lsrk contains a test provider. The four Rust trait
declarations stay in the adapter. K has no dynamic trait implementation.
The portable interface retains the native AccessDenied tag on Wasm.

Refusal equality lends pairs of UTF-8 pieces of at most 64 KiB.
K compares the tags and bytes, including empty reasons. The adapter
advances only after an equal response and cuts at character boundaries.

## Reproduce

Run `./check.sh` here or invoke it by path. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE. Export K_PIN and
EXACT3_PIN for the compiler and source tree in use. The check records
both values and the output of `rustc --version` in [evidence.json](evidence.json).
Use Bash, Python 3.9+, Node, Clang, ar, lld and an offline Cargo cache. A Linux host without
wasm-ld records the skipped link and replay explicitly. Set SDKROOT on
macOS if the default SDK is incompatible with lld.

`./check.sh k` tests and builds the committed K with no Rust tree.
Each seeded mutation command has a 60-second deadline. A timeout fails
the check. The full run verifies the recorded seeds against the compiler
pin and hashes of joined tests, vectors, mutation table, owner where used
and scripts. On a miss it runs the fixed-vector comparison first and
requires a failing three-arm test for each remaining edit.
Direct Laser calls have 180 seconds and each reference or integration
stage has 600 seconds, including its child processes.
The check also runs the sibling import tests and, when the web fixtures
are available, a scratch copy of the web value consumer with the shared
I/O names substituted. The full check records these results under
`rungs.2.shared`. The full check reharvests Rust, compares both frozen vectors and
their K encoding, rejects mutations, compares native and Wasm outputs
and runs Cargo integration. Results go to
`$CARGO_TARGET_DIR/exact3-sfl/evidence.json`. The checked-in copy
records the last measured run. `./check.sh bench` adds three alternating
pairs after a warmup. A trap invalidates unpublished work. Keep all
editable storage disjoint.

The adapter probes compare the default inventory answer, both name
operations and refusal equality. The generated cases include equal
prefixes, different tags, control characters and non-ASCII reasons.

The full check also compiles the staged adapter beside the original
crate. Each probe requires the expected K entry counter to advance
and the answer to match Rust. In a second pass the audit archive changes
one K reply per process. The public answer must change without a trap.
The generated comparisons and negative controls use this separate binary.
The join uses C locale ordering.
After all stages run, a stale compiler or Rust pin, source hash, Lean
total or required comparison count fails the check. Inspect the new
report in the build directory before updating the committed copy.

The differential harness has 340 local lines and 749 shared lines
in store/api/oracle. These include the generated-input tests and call
counter harness. The adapter has 122 local lines and 19
shared lines. Counts exclude the entry script, mutation data, generated
vectors and bindings, and original Rust declarations and tests copied
during the run. None count as ported source.
