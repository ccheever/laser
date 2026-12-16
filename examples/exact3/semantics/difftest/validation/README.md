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
widths over all 256 byte values. For categories, the largest escape
replaces one backtick with five bytes. The buffer
also reserves separator space. Preparation, type checking, module
emission and command execution remain in Rust. See the parent API for
the check and run entry points.

The adapters occupy 50 Rust lines. The probe has 78 Rust lines and
the replay 38 K lines. Python uses 87 lines here plus 170 shared runner and control lines,
and the shell wrapper has 12.
