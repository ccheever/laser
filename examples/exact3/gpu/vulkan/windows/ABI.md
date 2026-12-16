# Vulkan window calls

Every export edits one borrowed slice of u64 words. Indices below are
zero-based and ranges are inclusive. Table indices use the low 32 bits.
An absent row is 0xffffffff. Native identities and serials are full width.
A native result occupies the low 32 bits and is interpreted as signed.
The vector format is [name, before, after, return]. See
[the replay inputs](oracle/extended.vectors) for complete calls.

## Calls that suspend

gv_chain_step, gv_window_step, gv_windows_draw and gv_windows_xlib use
the same header. Return 0 finishes, 1 requests a call, 2 refuses, 3
requires capacity and 4 rejects stale or invalid state. Inspect word
14 on refusal. A refusal can follow cleanup requests.

| Words | Meaning |
|---|---|
| 0, 1, 2 | Generation, last ticket, pending operation or zero |
| 3, 4 | Completion generation and ticket |
| 5–8 | Native result, value, count and completion status |
| 9–13 | Target, first, second, start and count of the request |
| 14, 15 | Error and requested action |

Use separate routing for independent owners. Start with zeroed storage,
supply a generation, then keep the last ticket across calls. While pending,
preserve the payload and action. Fill only the echo, completion and lent
output span. On return 1 repeat with the new ticket. Clear the old echo
and error before a new action. The window, draw and Xlib loops handle a
cancellation status of 1 at their cancellable steps. An issued acquire
or present consumes its actual result even when the caller stops waiting.
Release calls require acknowledgment.

Operations below are local numbers. Add 2048 to obtain GvRequest.operation.
The host supplies native storage and dispatches a single call. K owners
service descriptor checkout and return. These ownership transfers still
need a dispatcher in the integrated queue.

| Export | Local operation | Request |
|---|---|---|
| gv_chain_step | 1, 2 | Acquire an image, present an image |
| | 3, 4 | Read up to ten past timings, destroy chain |
| | 5, 6, 7, 8 | Create binary semaphore, create fence, wait for fence, reset fence |
| gv_window_step | 16, 17 | Count formats, read format and color-space pairs |
| | 18, 19 | Count modes, read modes |
| | 20, 21 | Count images, read images |
| | 22, 23 | Create chain, destroy unpublished chain |
| | 24, 25, 26 | Check queue support, query FIFO compatibility, query latest core capabilities |
| | 27, 28, 29 | Create headless surface, create desktop surface, invoke native creation callback |
| | 30, 31, 32 | Request Android frame rate, destroy surface, drop retained owner |
| | 33 | Reserved single call with target and two opaque arguments, no installed host binding |
| gv_windows_draw | 40, 41, 42 | Create vertex module, fragment module, sampler |
| | 43, 44 | Create descriptor layout, pipeline layout |
| | 45, 46 | Create pool, allocate 16 descriptor sets |
| | 47, 48, 49 | Create render pass, pipeline, source view |
| | 50, 51, 52 | Check out a set, write descriptors, create framebuffer |
| | 53, 54, 55 | Begin legacy pass, core rendering, extension rendering |
| | 56, 57, 58 | Bind pipeline, set viewport, set scissor |
| | 59, 60 | Bind descriptor set, draw three vertices |
| | 61, 62, 63 | End legacy pass, core rendering, extension rendering |
| | 64, 65 | Destroy object of the creation kind in word 10, return descriptor |
| gv_windows_xlib | 80, 81, 82, 83 | Initialize threads, open display, get root, create window |
| | 84, 85, 86 | Select structure events, map window, synchronize |
| | 87, 88, 89 | Read start time, check MapNotify, sleep 5 ms |
| | 90, 91, 92 | Resize, query geometry, read monotonic time |
| | 93, 94, 95 | Attach, destroy window, close display |

### Owner payloads

* Chain uses 30 words. Action equals the local operation. Words 16–21
  hold target, injected result, semaphore, fence, fence support and image
  index. Words 22–25 hold pacing, timing enable, stamp and timeout.
  Words 26–29 hold suboptimal, turn identity, retained turn and output
  handle, index or timing count. Backing timing records stay with the host.
* Window uses at least 32 words. Start lists with 16, 18 or 20. Start
  creation with 22 and a full capabilities query with 24. Words 16–20
  carry target and action-specific inputs. Creation uses old handle,
  injected failure and configuration token. Desktop creation checks
  platform and both handle tags before using the display token. Words
  21–23 retain new handle, owner and retirement or close guard. Words
  24–28 hold list counts and capabilities tokens. Lists begin at 32.
* Drawer uses at least 40 words. Actions 1–5 initialize, draw, retire
  transient holdings, close and grow a pool. Keep one rendering path
  per drawer. See the field map in draw.lsrk. Reserve three words per
  cached format and one per pool. The flight owner must wait for completion
  before action 3 on a submitted draw. Drain flights before action 4.
* Xlib uses 23 words. Actions 1–4 open, attach, resize and close.
  Words 16–22 are display, window, root, width, height, start time in
  nanoseconds and platform. Geometry returns width in the low half of
  word 6 and height in the high half, with Xlib success in word 5.

## Calls that finish synchronously

| Export | Inputs and outputs |
|---|---|
| gv_windows_config | Words 0–16 hold current and supported transforms, usage, logical, current, minimum and maximum sizes, requested and advertised formats, conversion flag, alpha mask and image count limits. Words 17–23 return first vertex, dimensions, format, alpha, count and usage. Failures 1–6 mean transform, extent, format, usage, alpha and capacity. |
| gv_windows_select | Extends config with mode presence, usage, alpha and counts in 24–28, two feature masks in 29–30, count in 31 and pairs from 37. Returns color space, transform, mode, readable and color attachable in 32–36. |
| gv_windows_answer | Suboptimal, turned, previous turn, current turn. Updates the previous turn and returns suboptimal or 2 for short storage. |
| gv_windows_rotation | Transform, mask, color attachment and size in 0–4. Quarter turns, first vertex, extent and axis swap in 5–9. Returns 1 for unsupported rotation, 2 for invalid transform and 3 for capacity. |
| gv_windows_shader | Stage 0 vertex or 1 fragment, word offset, returned full length, then the available prefix from the offset. |
| gv_windows_sets | Operations 1–4 add a pool, borrow, mark submitted and release. The header has 26 words and each row takes nine. A borrow returning 1 requires pool growth. See sets.lsrk for the field order. |
| gv_windows_live | Action, live row, retired row, operand row, status, expected old row. Actions 1–6 install, retire, acknowledge destruction, check acquire, check close and replace. |
| gv_windows_parts | Count, views flag, fences flag, supplied words, output credit, then image records and three semaphore and fence pairs. Appends five words per image and four per slot and reduces credit on success. |
