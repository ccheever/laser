# Unicode table study

[observed] The first slice implements East Asian Width. The five Rust
assertions pass in one three-arm K test. Both targets match the oracle
on 1,124,123 inputs (all code points including surrogates, 11 boundaries
and 10,000 LCG draws). Forcing tag zero fails the test. Lean approves
6/16 sites on each target. The remaining 10 keep their checks. The
input arrays are immutable and the lookup certifies no allocation.

[observed] The root offline Cargo command failed before building this
crate with `failed to get ibex-bc` and `can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The isolated workspace links the original files and copies workspace
metadata and the release profile. Six Rust tests pass, one hourly test
is ignored. `--static-lib` also failed here with `ar: illegal option -- D`
and `ar rcsD failed (exit status: 1)`. Compiling the emitted C directly
gives the same ABI and leaves the compiler and toolchain unchanged.

[inferred] Packed private literals like the grapheme trial's avoid
per-call table loans. Transcribing the original byte arrays preserves
the reference's data budget and exercises K indexing independently
of the Rust implementation. Timing and memory follow the full crate.

[observed] Line break adds run leaves. The low 16 bits need only a
small population count. The four staged masks are K arithmetic. Both
targets match the same inputs and version. Two tests pass, four mutations
fail, and Lean approves 11/38 sites per target.

[observed] Bidi passes three tests cumulatively and both exhaustive
comparisons. Adding the signed entry to the scaled code point in K keeps
the two kind bits intact. The oracle checks that no mirror maps to zero.
Lean approves 23/62 sites per target.

[observed] Grapheme, Indic and category tags share a single byte in the
pin. Extended pictographic uses independent flat leaves. The four tests
and two differential runs pass, including the invalid scalar guards.
Lean approves 39/88 sites per target.

[observed] All five library cases plus a boundary test pass. Both
targets agree with Rust on 1,124,123 rows, including extension counts,
all elements, the first excluded index and the 46,591-byte total.
All 21 source mutations fail tests. The checked indexed interface
preserves order and avoids a long-lived slice across the ABI. It
repeats the extension lookup for each element. Lean approves 61/130
sites per target. No shared helpers or external dependencies.
