step: read REQUEST.md, SPEC.md, kvstore/src/main.rs and changes/fixtures/01-notes; values are stored as the printed tail "NAME QTY TAGS", so a note can ride along as " note=TEXT"
friction prior-clash: base goldens 11-cursors, 13-boundaries, 14-images, 15-load-structure contain `save` lines in image version 1, which the change says must now be version 2, so those `image` lines can no longer match byte for byte
step: put accepts an optional sixth field note=TEXT (valid_note: 1-200 bytes in 0x21..=0x7e); the stored value is now the line tail from NAME onward, so printing needed no change
step: save writes LKV1 version 0x02 with a per-record note flag (0, or 1 + u16 length + bytes), splitting the stored value with splitn(4) to recover the note
step: decode_image accepts version 1 (no notes) and version 2 (flag must be 0 or 1, note re-validated); anything else stays bad image
friction prior-clash: 14-images golden line 41 says `bad image` for `load 4c4b56310200000000`, which is now a valid empty version 2 image (`loaded 0`); recorded as an explicit SUPERSEDED entry in tests/fixtures.rs rather than editing the golden
friction language: the test helper `fn hex` was shadowed by upgrade_image's parameter named `hex` (E0618 expected function, found &str); renamed the parameter
step: tests/fixtures.rs compares base goldens byte for byte except image lines (upgraded v1->v2 by upgrade_image) and the SUPERSEDED line; added change_fixtures, note put/get/errors, save v2, load v1+v2, bad note images, and loading the pre-change v1 image from 14-images.out
step: cargo test --release: 9/9 pass; 12/16 base goldens byte-identical, the other 4 (11,13,14,15) differ only in save output (and the one superseded load); benchmark output identical
final: base=16/16 change=1/1 bench=identical
