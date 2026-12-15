# Integration

Use the production files in join order, after base/join, base/data.join
and saves/head.lsrk. The standalone command assembles those inputs in
scratch. The combined build should supply each once. Private archive
values never carry Rust pointers. A decoded root owns offsets into the
original immutable bytes. Pass those bytes and the matching expanded span
tape together to gc_assemble_autosave. gc_compact_save accepts the wire
bytes directly. Both write into unpublished caller loans.

The host application still supplies typed Sim data, Store operations and
thread execution. The worker takes an exclusive queue loan only during
a transition. It must release that loan before invoking a Store or a user
callback. The native integration test is isolated under CARGO_TARGET_DIR.

## For the lead

No shared declaration changes requested. Keep gc_compact_save and
gc_assemble_autosave unique to Archives. The saved header reader comes
from Saves.
Use effects.lsrk and capture.lsrk from the archive join for the host
request records. Only the provider needs concrete game and Store types.
The host supplies the user's game, content builder and transform when
requested by K. No shared callback type is required.

The joined `vendor/game/data/text.lsrk` and `vendor/game/data/digest.lsrk`
(listed in `base/join`) are older copies: they equal laser commit
`ede7efbc`, not the current `game/data/`. The archives K reaches the old
`gd_utf8` loop through the codec's `gd_blob(text: true)` when it reads
capability names. That loop rejects overlong forms, surrogates and values
past U+10FFFF. The generated compact_save stream passes capability names
of every single byte value and a two-byte name through it with Rust's
answers, but it is a private copy of shared code. Please
refresh both files from `game/data/` in the lead's join. `STALE-BASE.tsv`
names no file under `game/core`, and `archives/` vendors no copy of `base`.
