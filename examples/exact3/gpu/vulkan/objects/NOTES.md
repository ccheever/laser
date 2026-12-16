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

## Descriptor loans

All offsets below start at zero and count u64 words. Use the profile
and device tags after preflight. Pass raw float bits, positive native
handles and zero for absent handles. A failed operation does not publish
its scratch. The corresponding Rust fixtures in oracle/ show complete
example inputs and the observed field order.

| Export suffix | Words | Input fields in order |
|---|---:|---|
| texture | 21 | Width, height, format, usage, sample count, array layers, levels, presentation |
| view | 18 | Format, usage, array layers, levels, explicit mip flag, base mip, mip count |
| sampler | 22 | Address, min, mag, mip, compare flag, compare tag, anisotropy enabled, device limit, requested anisotropy |

The outputs follow the input fields. A zero layer count denotes a
non-array texture. A view returns separate sampled and attachment
ordinals. If these match, create and destroy the underlying view once.

For gv_objects_binding put the binding count in word 0. Word 1 returns
the linear sampler flag. Words 2 through 9 count descriptors by Vulkan
type. At word 10 begin rows of 22 words. Supply the binding number,
kind, stage, native handle, offset and range or base mip and mip count,
resource index, linear sampler flag and one reserved zero. The remaining
13 words return layout, write and access fields for this binding.

For gv_objects_pipeline supply 40 header words, three per vertex slot,
four per attribute and nine per color target. Header inputs 0 through
16 hold slot, attribute and target counts, depth present, write, compare,
constant and slope bias, topology, restart, cull, front, samples, render
pass handle, feedback enabled, stage count and probe state. Slots carry
stride, step and attribute count. Attributes carry location, a spare word,
format and offset. A target carries format, mask, blend flag and the source,
destination and operation triples for color and alpha. The call rewrites
these rows in native form and fills header words 17 through 39. Preserve
the original descriptor separately for retry. The pipeline fixture reads
the equivalent Vulkan values before the Rust callback releases its arrays.

For gv_objects_pass supply color count C, depth flag D, samples and a
pipeline compatibility flag. Each of the C+D rows holds format, layout,
load, store, view identity, raw view, resolve identity, raw resolve,
resolve layout, resolve identity present and the two words of the clear
union. The depth row is last. Reserve 5+14*N+4*C output words where
N=2*C+D. Three counts precede N nine-word attachments, N reference
pairs, 2*C+1 optional identity pairs, N raw handles and N clear pairs.
The counts give actual attachments, resolves and clear prefix length.
For gv_objects_render_pass pack only the occupied attachment and reference
rows after six header words holding profile path, extension availability,
attachment count, C, resolve count and D. The first two words become
the selected native path and the subpass count.

## Verified modules

Lend verified names and code to gv_objects_register. The private
GvObjectsModule uses GvSpan for both byte names and u32 code. K retains
the spans in separate arenas and appends a NUL outside each name's count.
GvShaderEntry.reflection is the first module index. Its stages field is
the row count. The words and word_count fields cover all code in the
registration. A failed registration restores all four lengths and leaves
the native handles with the caller. Use gv_objects_entry with the interned
key, generation, stage and exact name bytes. Its output selects the first
matching row. Keep the arenas alive for the device generation.

## For the lead

In SEAMS.tsv add gpu/vulkan/src/ffi/resources.rs to the context row in
sorted order and raise its lines waiting from 8738 to 9074. This missing
path breaks the partial-path subset assertion in oracle/seams.py.
The render pass now borrows the native device through the ash adapter.
No field change is needed.

The combined runner also reports four undeclared workers files
(compiler, compiler_owner, handoff and warm_queue) and a manifest
comparison finds five under admission (image, maps, property, select
and stream). Please reconcile those manifests with their owners.
All objects production files are in join.txt. The declared graph can
be built separately in scratch. That is a diagnostic only.

Please publish the immutable finished-frame reader and descriptor changes
in NEEDS.md. It must yield command index, kind, typed descriptor and byte
spans. Feed verification results and binding minimums to staging. The
registry can now retain names and module words after that call.
The queue must publish once on acceptance and drive retirement
on completion. The native boundary needs a context lease, allocation
tokens and typed dispatch for opcodes 1536 through 1551.
