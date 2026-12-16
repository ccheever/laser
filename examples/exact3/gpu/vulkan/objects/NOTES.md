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
