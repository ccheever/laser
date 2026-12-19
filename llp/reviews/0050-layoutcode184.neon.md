# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/layoutcode184.txt, SHA-256 8e5a81e05737a2f5dbd3c32074a3a62d89f48a06e8d5c275416355e47262c1d0

**Bugs & Risks**
1. **Unchecked dormant variants in `Body::parse_in` (`entry.rs`, `expand.rs`):** `Builder::conditional` does not gate on `inspect`, and `Entry::parse_in` hardcodes `variant = 0` without iterating `choices`. Public builds currently reject `place`, masking this, but any future `Entry::parse_in(..., Some(m))` call will silently skip dormant variants. Gate `conditional` on `inspect` or enforce variant checking at the `Body` boundary.
2. **Duplicate-stage failure (`inspect.rs:encode`):** `File::create_new` on `alternative-{mask}.s` fails if `obligations` is invoked twice on the same `stage` directory.
3. **Test gaps (`tests.rs`):** `layout_choices_check_even_unselected_combinations` tests `dense` (`offsetof == 0`), where the flipped arm emits `add x2,x2,#0`—never exercising a non-zero offset in a dormant arm—and does not test `else:` with mismatched indentation or `comptime if` before `entry:`.

**Performance & Beating Rust**
- **Compile-time:** `Plan::obligations` spawns `llvm-mc` up to 8 times sequentially per procedure. Batching variants into one `llvm-mc` invocation (delimited by labels) eliminates 7× subprocess overhead without weakening checks.
- **Runtime (`walk.lsrm`):** `add pcs,pcs,#(offsetof(Slot.pc))` runs before `cmp size,#256` and `cbz left,bad`, taxing empty/rejected inputs. Hoist it after `cbz left,bad`. To beat Rust without weakening guarantees, unroll 4× and shorten the per-step `sub`/`cmp`/`ccmp` dependency chain (or pair stores with `stp` when `sizeof(Slot)==4`) under the same proven loop invariant.
