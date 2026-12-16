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

## Storage and fixture calls

The following exports take the same word-slice ABI. They finish in the
current call except for the Xlib owner's final two close requests. The
host keeps the backing bytes stable and K controls when rows are live.

| Export | Payload and result |
|---|---|
| gv_windows_flight | One descriptor pool per call. Word 0 takes 1 to transfer a recording, 2 to submit, 3 to release. Word 1 is the submitted or completed serial and 2 is the pool. Use the draw positions 23, 26–28 and 37. Sixteen rows from 40 store descriptor, source, destination, framebuffer, encoder, serial, submitted and held. A premature release returns 2 without clearing the row. |
| gv_windows_context | Generation, loss latch, idle wait, present fence support, injection site and VkResult enter in 0–5. The latch updates in place. Words 6–12 report first loss, loss classification, release eligibility, mode selection and the site, error kind and raw result. |
| gv_windows_creation | Inputs 0–10 carry surface, old chain, mode selection, format, color space, width, height, usage, transform, requested images and alpha. The create payload in 11–28 carries the handles, minimum count, format, color space, extent, layers, usage, sharing mode, family count, transform, alpha, present mode, clipping, flags, mode count and optional FIFO. |
| gv_windows_past | Native result and count in 0–1, returned count in 2. The native span begins at 3. Published records begin at 53 and contain id, desired, actual, earliest and margin. SUCCESS and INCOMPLETE publish only the returned prefix. |
| gv_windows_x_owner | The Xlib header plus reference count at 23. Start with one reference. Action 5 retains and 4 releases. Resume the final release with the ordinary Xlib echo until it finishes. |
| gv_windows_pixels | Transform, logical size, output size and two consecutive spans of packed RGBA pixels. The destination follows the source. The call projects expected native readback order. It does not submit graphics commands. |
| gv_windows_front | Displayed image or absent, saved flag, index and suboptimal, next test index and suboptimal, wait result, spare and caller semaphore/fence pairs, returned index and suboptimal, error and chain. Word 4 is the fixture's sequential index stream. |
| gv_windows_host | Action 0 maps a fault to point, result and count. Action 1 stores or clears a held serial. Action 2 takes renewal, id, logical size, native size and check_attach result. Results start at 8. |

### Surface boundary fixture

The Rust event judge stays independent. K returns the first release
refusal category and clears its temporary history fields before returning.

* gv_windows_status takes immediate, previous status, injected result and
  returned result. Word 1 retains a persistent error.
* gv_windows_arm takes result, simulated and native flags, optional stall
  (2^32 absent), event count, shown count, state, arm position, serial
  and remaining misses. The tail holds earlier submission serials.
* gv_windows_wait takes state, serial, misses, timeout, violation count
  and reset flag. The tail contains event-tag and serial pairs after
  arming. State codes 0–4 are pending, signalled, uncertain, unarmed and
  absent.
* gv_windows_release takes held-front flag and eight words per event.
  Each row carries the Rust Event tag, four arguments and three scratch
  words. A submit expands to one row per wait. Release rule codes 0–3
  are absent, evidence, closure and loss. The exact event mapping and
  refusal categories are in oracle/history.in.

## Typed outcomes and shared ownership

These calls accept full borrowed snapshots. The caller retains storage
between calls. The K functions index, change and return the records.
Do not interleave them with the suspended request header above. Use a
single generation for a loan and preserve the native resources behind
each ID through the corresponding release.

### gv_windows_outcome

Words 0–11 are generation, instance, physical device, device, queue,
family, profile, properties, compiler, memory, idle and lost. Words
12–18 supply point, error variant, raw result, first and second payload
words, text length and submit phase. The variants in order are extent,
transform, Vulkan and refused. For refused, the first payload word is
the offset into the owner's byte arena. Phase 0 precedes submission
and 1 means a queue attempt. When embedded in another call, word 14
is zero on success. Supply a nonzero failure marker for an error with
no raw code. Only the Vulkan variant copies that word into the error.

Word 11 returns the updated native loss latch. Words 19–30 return
point, variant, native code, width, height, transform, text offset,
text length, submit phase, first native loss, recovery required and
idle lease releasable. Timeout requests recovery without confirming
device loss. The following four calls use this prefix on failure.

### gv_windows_pictures

Supply submission and completed serials at 31–32. Words 33–34 return
unique acquisitions and consumed pictures. Each 36-word row from 35
has these relative offsets.

| Offset | Contents |
|---|---|
| 0–3 | View, first command, attempted command, dedicated encoder flag |
| 4–8 | Chain, image count, slot, index, previous serial |
| 9–17 | Image and view handles, wait and signal semaphores, format, width, height, rotation, readback |
| 18–24 | Buffer, encoder pool, descriptor, set pool, source, destination and framebuffer |
| 25–30 | Returned ordinal, slot, image index, pending, last serial and consumed flag |
| 31–35 | Released buffer, descriptor, source, destination and framebuffer |

The first view occurrence supplies the picture. Only the matching
consumer gets the saved payload and any available release handles.
Use independent loans per consumer and initialize release words to
zero. A pre-submit failure returns leases immediately. A queue failure
keeps leases through the serial and leaves the acquisition pending.

### gv_windows_owners

Word 31 selects a view. Actions at 32 are acquire (0), submit (1),
replace (2), acknowledge retirement (3) and check close (4). Words
33–36 give the replacement or acknowledgement ID, slot, image index
or new image count, and serial. From word 37 each 14-word row holds
view, native identity, width, height, format, active and retired chain
IDs, readback, status, image count, slot, image index, last serial and
pending. Chain IDs here are table indices. Check the returned row even
on refused replacement. The old chain is no longer active. Only a
touched chain waits for acknowledgement.

### gv_windows_probe

Give one owners row through word 50 for an acquire or replace request.
Words 51–53 specify usage, required optimal features and sample mask.
Rows from word 64 each have twelve fields in GvFormatSnapshot order.
The last feature query for a format supplies linear, optimal and buffer
features independently of usage. Image limits require an exact usage
match. Words 54–63 return those three flags, sample mask, width,
height, layers, levels, byte limit and support. Failed image queries
grant zero limits. Only a successful match starts the owner transition.

### gv_windows_chain_event

Words 31–36 give the native chain ID, image count, slot, image index,
last serial and pending. Word 37 selects acquire, abort or submitted
present in order from zero. Words 38–40 give the candidate slot, image
and serial. A retry reuses a pending acquisition. A failed present
after submission still publishes the serial and clears pending.

### gv_windows_delivery

This call has its own 23-word layout. Words 0–7 are source, run,
last target taken, taken flag, callback time, target, period and pending.
Words 8–14 carry untaken count, latest display time, rate in Hz (zero
when absent), phase, enable time, active flag and terminal flag.
Word 15 selects publish (0), observe without update (1) or take (2).
Supply request run, callback time or current time, target and period
at 16–19. Read wake, resume and usable at 20–22. Only a pending slot
or a usable take makes the payload meaningful. Times are nanoseconds.
