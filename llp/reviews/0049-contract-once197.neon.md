# LLP 0049.017.011, Composition by contract, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/once197.txt, SHA-256 a2cc14a1707c44877b8e99a6dab2d4fce617881fc4906081935414c51a103452

### Compiled Consumer Reuse
Yes, this is real compiled consumer reuse. `open/replay.sh` compiles 33 core/consumer `.olean` artifacts (`Through`, `Reject`, `Application`, `Sample`) once against abstract typeclasses (`Binding`, `Fare.Verified`, `Sites`, `Selection`), removes `.lean`/`.quote` sources, and binds two distinct linked implementations (`Elm`, `Fir`) and two return-register handoffs (`x6`, `x7`) while verifying unchanged SHA256, inode, mtime, and size of all 33 `.olean`s.

### Soundness, Vacuity, Scope, and Replay Blockers
- **Soundness / Architecture**: Kernel soundness holds (standard axioms only, no `sorryAx`), and `Provider.feed`/`fare` plus `Bound.same`/`stale` close image-identity and symbol-mismatch gaps. However, `open/stage.py` relies on brittle textual surgery (`section BoundImage`/`Contract` slicing, `omit` injection, pasting `Forward.lean` into `Adapter.lean`), duplicating `Fare.total`/`answer` across namespaces.
- **Vacuity / Coverage**: `Sequence.step`/`replay`/`mixed` are non-vacuously instantiated in `Bound.lean`, but `Reject.lean` (`refuse`) is never exercised in `Application.lean` or `Bound.lean`—error-path reuse is only typechecked, not composed into `History`.
- **Scope**: `Application.lean` hardcodes a fixed address layout (`4096..16400`) and caps capacity/input at `1024` (vs. `1048576` in machine code). Host dispatch, `loadInput`, provider selection, and K wrapper lowering (`k_charge`) remain unproved.
- **Replay**: `open/replay.sh` uses BSD/macOS-only `stat -f '%N %i %m %z'` (breaks on Linux). `switch/replay.sh` mutates `.lsrm` files via `awk`/`sed` for `x7`, and `stage.py` hardcodes `Elm`/`Fir`/`x6`/`x7`.

### What Would Improve It
Replace `stage.py` text-slicing with native Lean modules/structures parameterized directly over `Binding` and `Handoff`, unify `Fare` definitions so `Adapter.lean` needs no bridging lemmas, compose `Reject` into `Application`/`Bound`, and replace `stat -f` with portable Python/POSIX checks.

### Challenging Rust Comparisons & How K Could Beat Rust
Comparing K’s verified linked boundary against shipping Rust on functional tests conflates assurance tiers: Rust relies on unverified LLVM lowering and must drop into `unsafe` (forfeiting guarantees) for handwritten assembly or custom ABIs. Conversely, K’s proof boundary still pays heavy manual proof cost and unproved host glue.

K can beat Rust with equal or stronger guarantees by exploiting what Rust’s borrow checker and C ABI cannot: (1) **verified custom calling conventions** (`Carrier`/`Handoff` passing packed state in `x6`/`x7` without ABI spills), (2) **machine-checked micro-optimizations** like `Cached.lean`’s dual-header register cache that LLVM misses across alias boundaries, and (3) **cross-visit invariant threading** (`owns`/`Ready`) to elide redundant bounds/capacity checks without `unsafe` trust gaps.
