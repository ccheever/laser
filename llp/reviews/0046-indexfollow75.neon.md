# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indexfollow75.txt, SHA-256 b3cc50441fc44ef1fa28785f41bf0c8ecd57969b9780fd3ddd5f8d520145e02e

**1. Early predicate agreement**
Naming `Predicate` (`odd|maximum|unequal|atLeast`) and generating C/Lean from one source fixes the `B.NE`/`B.HS` mismatch. Defect: `early` skips `Move`, `Sub`, and `AddImm` without checking whether they clobber `a`/`b` before `pc`, while the C guard reads entry `frame.reg[a/b][0]` (relying on unseen `checkExit` to reject clobbers).

**2. Retaining multiple bounds**
`support` prepends `[.compared r k]` to `(prior tabs e (.below r k)).toList` on `lowerEdge`, and Rust augments `after` without dropping prior `Below` facts—fixing the lost bound. Defect: `writesW` checks only bit 31 (pair) or bit 30 (single) on loads, which would misclassify sign-extending 64-bit loads (`LDRSW`/`LDRSB`/`LDPSW`) as `.narrow` if ever decoded; Rust’s `Op::Lsr` also proposes `Narrow` without verifying 32-bit `#0` shift.

**3. Block extent theorem**
`coverAt` proves `Covered`, but `allowsBlock` checks `s.high ≤ (t.bytes : Int)` without `0 ≤ s.high`, letting negative `s.high` silently clamp to `0` via `.toNat`. Moreover, `Covered` universally quantifies `(i, n, stride, bytes)` without linking `Justified` to concrete register state.

**4. Dual-limit schedule & 64-bit guard**
Driving the clock from 32-bit `w8 = len(links)` keeps 64-bit `limit = 2⁶⁴−2` out of the step bound. Defects:
- For `init == ENTRY`, the guard sets `c{r} = frame.reg[r][0]` without dividing by `stride`, and `stride > 1` only requires `Predicate::Odd` (`% 2`), missing divisibility for `stride > 2`.
- `ws.getD to 0 &&& 0xff00001e != 0x54000000` guards `B.EQ`/`B.NE` targets only, not `B.HS`/`B.LO`.
- `cbz x8, invalid` in `cycle` is dead code (`w2 < w1` already guarantees `w1 > 0`).

**5. Rust comparison & faster K route**
The 4,900 oracle cases and 144 Rust calls are finite differential testing, not an equivalence proof; the 76,976 vs. 72,344 step comparison omits the 410 `2⁶⁴−2` cases and incurs dual-counter overhead every round. **Faster K route:** compute `w8 = min(x3, len)` once before `step` (retaining `c8 = len` as a sound 32-bit clock upper bound) and drop `cbz x8, invalid`. This removes `sub x3` and `cbz x3` from the hot loop (~13% fewer ops/round) while preserving all index, clock, and `2⁶⁴−2` guarantees.
