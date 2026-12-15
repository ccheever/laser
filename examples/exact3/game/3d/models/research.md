# Model session notes

## Look overrides

The scope lends a look and three row indices. Factors use the same
presence bits as G3Override. The GPU layout uses four consecutive bits,
so K remaps them on output. Surface mode implies all materials. The
shadow flag alone requests no effect payload. Distance and translucency
share one flag in the GPU row and occupy distinct words. The grow start
uses raw words, even when they happen to be NaN encodings.

The observer compiles the original model_look.rs and encode.rs against
the unmodified crate. It appends one reader for private fields. The 320
rows cross sixteen combinations with twenty magnitude and bit boundaries.
The probe checks both the compact state and all 128 bytes after packing.
The seed 1 sweep first caught 36/40. An exactly sized buffer and disabled
fields with nonzero backing words catch the four remaining edits. The
repeat refused 40/40, with no timeouts. No provider stand-in is used.
