# Numbered file interface in K

Each trait object becomes a request and response exchanged synchronously
with a concrete provider. The host retains actual storage, native names
and I/O. K chooses each request, including the order and stopping point
for publication and retirement. A provider must complete the current
request before asking for the next one.

| Rust | K | Owner |
|---|---|---|
| FileNumber | u32 | provider |
| Refusal NotFound, ShortRead, NoSpace, Host, AccessDenied | SflReply with status, optional validated UTF-8 reason loan, length for successful len | provider retains reason during response |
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
methods. Tests of NativeNames call order and failures use the differential
provider because these dependents do not call the publication helpers.

## Reproduce

Run from the lane root in Bash on the pinned macOS host.

```bash
source "$PWD/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/store/files"
./check.sh
./check.sh bench
```

The check builds isolated scratch copies using Cargo offline and locked,
checks the Rust vectors against the compressed input and output in
`oracle/`, embeds them in a generated K test, runs mutations, verifies
and builds both targets, compares the full native and Wasm traces and
runs the adapter tests. See [evidence.json](evidence.json) for counts.
The bench command reuses the release build. Run the check first after
any source or pin change. A trap discards unpublished work with unknown
charge. All editable storage loans must be disjoint.

The differential harness here has 134 source lines plus 360
shared lines in store/api/oracle. The adapter has 93 local
lines plus 19 shared lines. Counts exclude the entry script,
mutation data, vectors, generated bindings and original Rust declarations
and tests copied at build time. No scaffolding counts as a port.
