step: read REQUEST.md, SPEC.md, guide and kvstore sources; baseline native build passes 16/16 base fixtures, bench identical, notes fixture fails
friction prior-clash: `save` goldens in base fixtures 11, 13, 14, 15 are version 1 images, but the request makes `save` write version 2, so those four lines cannot stay byte-identical; goldens left untouched and compared with image lines converted v1->v2 by an independent script
step: btree.lsr: note stored as a third arena range after the tags with length in a new `xlen: List<u8>`; set_rec takes the note range, free_rec/compact count it via rec_len
step: format.lsr: push_record appends ` note=TEXT`; valid_note checks 1 to 200 bytes in 0x21..0x7e
step: main.lsr: `put` accepts 5 or 6 fields; the sixth must be `note=` plus a valid note, else `error line N`; the 5-field form stores an empty note (removing any old one)
step: image.lsr: save writes version 2 with a per-record note flag; load accepts versions 1 and 2, read_note rejects flags other than 0/1 and out-of-rule notes
friction prior-clash: base fixture 14-images line 41 `load 4c4b56310200000000` expects `bad image`, but an empty version 2 image is valid under T3 and prints `loaded 0`; recorded as the one override in scripts/v2_overrides.txt
step: scripts/v1_to_v2.py (independent v1->v2 image converter plus overrides) and scripts/fixtures.sh run base, change and bench checks
friction prior-clash: the existing tests.lsr "image round trip" test asserted a version 1 `save`; rewrote it for version 2 and kept its v1 hex as the saved-before-the-change load test
step: tests.lsr: added tests for notes on put/get/scan/cursors, malformed notes, version 2 round trip, loading a version 1 image saved before the change, and bad version 2 note bytes; bin/laser test kvstore 14 passed
step: native build; bench output identical, CPU ~0.59s user and peak RSS 30.6 MB vs 30.0 MB before
final: base=16/16 change=1/1 bench=identical
