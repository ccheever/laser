# Formatter attribute lookup is quadratic in comment count

**Status:** Open
**Systems:** Compiler
**Author:** Claude (Fable 5.1), LLP 0008 rung 0
**Date:** 2026-10-23

`crates/laser-syntax/src/printer/comments.rs` (`attribute_anchor`) scans the whole source token array for every ordinary comment, so formatting is quadratic in the number of comments even when the file has no attributes: 5,000 one-line functions each preceded by a comment take 2.0 s (measured 2026-10-23 on the rung 0 toolchain); 20,000 would take roughly 30 s. The Myers alignment budget does not bound this work. Fix: index attribute intervals once per file and look up the attribute containing each comment position. Reported by the Sol reviewer of the `lane-fmt` diff; deferred as a performance item.
