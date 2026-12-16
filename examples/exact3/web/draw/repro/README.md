# Open parity checks

These line shares identify the directly affected Rust spans at the pin.
They are estimates of exposure, not a fraction of passing cases. A small
call site can cover a large external dependency. All three rows are partial.
Run `python3 -B repro/run.py` from the group to see the failing assertions
against the joined K. The output is in `repro/failures.json`. These are
open discrepancies and are excluded from the passing counts.

### drawing.rs

The missing capability is a chunked publication path for a file larger
than one K byte slice. Lines 81–91 cover read through module publication,
11/280 lines (3.9%). The 64-bit Rust reference reads a Vec and passes
the bytes on for checking. A successful read with byte count 2^32 fails
the K completion check. The bridge currently turns a file above u32::MAX
into a read error. `repro/drawing.lsrk` supplies the completion without
allocating 4 GiB. Merely accepting its count would leave the next module
and carrier slices unable to address the payload. This is a protocol
gap. Frame counts use u32 and wire::count can panic on a larger count.
The bridge passes encoded path components to K for containment, creates
provenance keys and checks read capacity. The Rust host also lends Value and plan fields, performs requested
filesystem work, applies map updates and dispatches region, census and
world callbacks.

### drawing_layout.rs

The serde_json diagnostic texts for malformed signatures differ. This
affects Layout::verify and the errors exposed to users by module::check.
Lines 17–34, 36–42, 368–372 and 455–456 cover 32/524 lines (6.1%).
The audit found integer range, unknown variant, syntax, surrogate and
position errors. The specific new regression vectors and the previous
short-record witness now agree. The independent edit stream in
oracle/bulk.rs still finds 12,990 different messages per 1,000,000
inputs with zero decision differences (32,835 before the ignored-field
and legacy-array fixes of 2026-12-16; compiler 3214567e). In repro/drawing_layout.lsrk
the args sequence lacks its opening bracket. Rust reports the map at
column 20 and K reports it at 21. The upstream mapped
Contract compiler and source-map query remain Rust calls at 389–390
and 411–413. The lead supplies these facts to the drawing group.

### drawing_module.rs

The missing capability is full per-payload WebAssembly validation with
instruction typing. Lines 34–35, 38–39 and 44–48 are the central
validation calls, 9/260 lines (3.5%). They guard every module.
`repro/drawing_module.lsrk` has i32.add on an empty stack. Rust reports
a type error at offset 0x17. The standalone drawer reader reaches the
missing-memory check. Keep wasmparser validation in the bridge. Its
whole-module pass can report a later validation error before an earlier
drawing-specific error. The K reader must only consume validated bytes.

