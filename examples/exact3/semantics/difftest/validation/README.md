# Expansion and lowering

Run `./check.sh` for direct comparison with the pinned routines and
`./check.sh k` for replay from the saved vectors. The parent gate builds
all providers and installs the adapters in a scratch copy of the crate.

`comparable` and `verdict` share `dt_exp_verdict`. Raw lines and optional
runner lines occupy one byte vector. A count splits the sources and a
presence flag distinguishes no runner from an empty runner observation.
The caller lends three span arrays of one word per byte. K splits raw
sections and CRLF, filters trace and lifted slot lines and publishes the
first disagreement and full retained projections. The type diagnostic is
independent. Status 1 denotes expansion failure, 2 and 3 select flat and
runner divergence respectively, 4 gives a structural difference and
zero gives agreement.

`hex` and `category` use `dt_lower_hex` and `dt_lower_category`.
Hex input is split at half of the ABI length limit so the output of
each call fits in one loan. The reference checks eight smaller chunk
widths over all 256 byte values.

For categories up to 64 KiB the adapter uses the single-call writer.
Longer lines use `dt_lower_part`. Start with eight zero words. Pass
the same input twice in order, setting `last` on each pass's final
chunk. Append the bytes written by each call. For an empty line
make one empty final call per pass. Lend at least five output bytes
per input byte plus eight bytes. No character-boundary alignment is
needed. The first pass publishes the tag and kind. It keeps absolute
message and detail offsets in K. The second emits the selected detail,
carrying pending punctuation, quoting and opcode fields across chunks.
Preparation, type checking, module emission and command execution
remain in Rust. See the parent API for the check and run entry points.

The adapters occupy 68 Rust lines. The probe has 120 Rust lines and
the replay 83 K lines. Python uses 105 lines here plus 284 shared
runner and control lines. The shell wrapper has 12 lines. The Wasm guard probe uses 18 JavaScript lines.
