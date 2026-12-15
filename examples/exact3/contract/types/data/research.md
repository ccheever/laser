# Static data in K

**Type** Research
**Status** Draft
**Date** 2026-12-15

Rust consumes str. The ABI separately refuses invalid UTF-8 and
the generator covers every isolated non-ASCII byte. The language
caps JSON depth at 64. The iterative descent uses three words per
open container. Each object keys its own rows by the combination
of container offset and decoded key bytes. The duplicate error
precedes the colon check. Split surrogate pairs and input cut
inside a UTF-8 sequence in a four-byte hexadecimal escape get
different messages. The base snapshot supplies scalar handling,
radix conversion, white space, short escapes and decimal rounding.
The pinned Rust parser accepts a plus as the first of four hex
characters. Reusing the strict base JSON parser for complete
documents would lose that case and the exact error sites.

The first slice passed 834 comparisons and 142 tests on each native
arm and Wasm. Suppression of the export changed the observations.
The one million generated strings use the Rust parser for results,
message text and location. The first integrated run passed 78 type
and two analyzer tests. The file stays partial for typed validation.
The lane excludes review. Astra 6.3, Fable and Neon remain open.
