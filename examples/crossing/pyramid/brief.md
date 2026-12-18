# Four-level texture pyramid, Darwin arm64

From a caller's contiguous row-major w by h array of packed u32 pixels,
compute and retain levels 1..4. Each level halves both dimensions.
Each byte lane independently becomes the average of the corresponding
bytes in the previous level's 2 by 2 block, rounded by (sum+2)/4
integer division. Round at every level. Lane 0 is the least significant.
All four lanes have the same rule. No padding between input pixels.

Provide two public C exports via the normal K ABI (status zero on
all calls and an out pointer for the actual result). Prototypes in K:

```
pub fn make(w,h:u32,src:Slice[u32],edit store:Slice[u32])->u32
pub fn read(w,h:u32,store:Slice[u32],level,x,y:u32)->u64
```

Valid w,h are positive multiples of 16 whose mathematical product fits
in u32. Require src.len = w*h, store.len = (w*h/256)*85 exactly.
Input and writable storage are disjoint, only u32 aligned. Write all
store words independently of their prior contents. Layout is yours.
No heap, external scratch, hidden conversion, global state, calls out
to other languages or retention of src. Use O(1) reads in read.
Make returns 1 on success, 0 on invalid shape without writing.
Read validates dimensions and store length independently, accepts levels
1..4 and zero-based x,y in range for that level. Return the pixel
zero-extended, u64 max on any invalid request. Document your layout.
Calls use ABI-valid slices including lengths zero. Invalid dimensions
and lengths may be large. No unchecked assertions about caller inputs.

Primary performance workloads are make plus 64 reads on each of
48 by 32, 640 by 384, and 1920 by 1088. Also time builds alone.
M5 Ultra. Beat an expert handwritten NEON row integrated with the same
public checks. Pick storage, control flow, scheduling, instructions,
helper conventions and verification approach. Verify as much as you can.
Demand and inspect actual linked instructions where feasible. Distinguish
proof, tests, ordinary release and test-only code. Leave runnable sources
and notes on validation, gaps and failed approaches. Do not modify frozen
tools or output, skip checks, or use the comparison implementation.
