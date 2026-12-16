# Objects group

The starting slice covers mip size, feedback, lazy heap selection and
eviction order. Keep the original shared records unchanged. See README.md
for the target public interface and coverage.csv for implemented paths.

## Memory ABI

gv_objects_memory edits 58 u64 words. Start with zeroed storage. Word 0
selects device buffer, staging buffer, image or transient image (0 through 3).
Words 1 through 8 encode GvRequest in field order. Set the generation, last
ticket and descriptor span before starting. Set 11 and 12 to buffer size and
usage for buffer creation. K owns handle, memory, size, dedicated flag, heap,
offset, failure and bound state in 9 through 16. Echo generation and ticket
in 17 and 18, native result bits in 19, value in 20, dedicated flag or memory
properties in 21, offset in 22. Supply the memory type count, compatible mask
and 32 property words starting at 23. Set 57 to cancel or to release a published
resource after completion. A generation-local caller must reserve disjoint
ticket ranges of eight per loan. Retain the loan across requests and teardown.

| Opcode | Effect |
|---|---|
| 1536, 1537 | Create buffer from size and usage, or image from descriptor span |
| 1538, 1539 | Query buffer or image requirements and dedicated flag |
| 1540 | Query physical memory properties |
| 1541 | Allocate for target with requested size, kind in bits 0–1, dedicated in bit 2 and heap in bits 32–63 |
| 1542, 1543 | Bind buffer or image to memory at offset |
| 1544, 1545 | Destroy buffer or image |
| 1546 | Free memory through the pool selected by kind |

Return 1 requests one effect. A zero return with operation 1 publishes the
bound object. Operation 2 is terminal cleanup. Status 2 carries native
failure bits or 2^32 for absent lazy memory and 2^32+1 for noncoherent
staging. Status 3 means no capacity and 4 means stale. Destruction and free
are infallible at this interface. The shim retains the requirements record
and opaque allocation token until the matching request consumes them.

## Object creation

gv_objects_create uses a separate 19-word loan. Word 0 selects Point
6 through 13 or 15, with the gated variants included. In order these
are image view, framebuffer, sampler, pipeline layout, shader module,
descriptor pool, set layout, set and render pass. Reserve four tickets
per operation. Words 1 through 8 again carry GvRequest. The descriptor
span is immutable while a request is outstanding. The caller retains
the device and owns the typed native scratch for each call.

| Word | Meaning |
|---|---|
| 9 | Successful native handle, initially zero |
| 10, 11 | Target and second argument, e.g. pool and layout for a set |
| 12 | Refusal as raw VkResult bits |
| 13, 14 | Generation and ticket echoed by the host |
| 15, 16 | Reply result bits and value |
| 17 | Corpus probe that suppresses the layout query |
| 18 | Cancel or release |

| Opcode | Effect |
|---|---|
| 1547 | Inject the named creation point, success in production |
| 1548 | Query layout support, value zero for unsupported |
| 1549 | Call the named constructor or allocate a single set |
| 1550 | Update descriptors on the returned set |
| 1551 | Destroy the named handle |

Keep the full loan through teardown. Operation 1 publishes and 2 ends
the loan. The caller retires the pool when the group is released. Sets
cannot be individually destroyed. Keep using the returned handle until
release only if the loan published. Cancellation after creation issues
destruction before finishing. Run gv_objects_render_pass before Point 15
to choose the native entry and initialize flags.

## Table lifetime

Use one live table per device generation. A payload is a stable node
index. The retained field counts direct parent holdings. Stage layouts
before their pipelines. Group layouts and pipeline layouts can outlive
their public entries. Advance completion only on a known serial. After
abort, destroy or commit, poll gv_objects_reap until UINT32_MAX and finish
each returned object's release before polling again. An uncertain submit
retains its holdings until the queue can prove completion or safe teardown.
Cache eviction, cancellation and view retirement likewise return one
native holding per call. Call repeatedly until the result is zero.

## For the lead

In SEAMS.tsv add gpu/vulkan/src/ffi/render_pass.rs and
gpu/vulkan/src/ffi/resources.rs to the context row in sorted order and
raise its lines waiting from 8738 to 9150. Both constructors borrow a
device. Neither path currently occurs in any row, so oracle/seams.py
fails its partial-path subset assertion. No field change is needed.

The combined runner also reports four undeclared workers files
(compiler, compiler_owner, handoff and warm_queue) and a manifest
comparison finds five under admission (image, maps, property, select
and stream). Please reconcile those manifests with their owners.
All objects production files are in join.txt. The declared graph can
be built separately in scratch. That is a diagnostic only.

Live staging requires the immutable device command view, descriptor
changes, retained verified module words, reflection and minimums in
NEEDS.md. The queue must publish once on acceptance and drive retirement
on completion. The native boundary needs a context lease, allocation
tokens and typed dispatch for opcodes 1536 through 1551.
