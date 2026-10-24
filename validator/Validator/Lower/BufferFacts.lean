import Validator.Lower.Footprints
import Validator.Lower.Source

/-!
[inferred] All vector loads start no later than n+1 and span sixteen bytes;
the 64-byte padding contract therefore covers their full addressed ranges.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit buffer spans.
-/
namespace Validator.Lower
open Showcase.IdentStep
set_option maxRecDepth 8192
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_span (a : Showcase.Spec.Args) (hn : a.src.toNat+a.n+64 < 2^64)
    (p off bytes : Nat) (hp : p ≤ a.n) (hb : off+bytes ≤ 64) :
    Span (sourceRegion a) (a.src+BitVec.ofNat 64 p+BitVec.ofNat 64 off) bytes := by
  intro k hk
  rw [BitVec.add_assoc,BitVec.add_assoc,← BitVec.ofNat_add,← BitVec.ofNat_add]
  change a.src.toNat ≤ (a.src+BitVec.ofNat 64 (p+(off+k))).toNat ∧
    (a.src+BitVec.ofNat 64 (p+(off+k))).toNat < a.src.toNat+(a.n+64)
  rw [add_toNat _ _ (by omega)]
  omega

theorem output_span (a : Showcase.Spec.Args) (hn : a.out.toNat+16 < 2^64)
    (off bytes : Nat) (hb : off+bytes ≤ 16) :
    Span (outputRegion a) (a.out+BitVec.ofNat 64 off) bytes := by
  intro k hk
  rw [BitVec.add_assoc,← BitVec.ofNat_add]
  change a.out.toNat ≤ (a.out+BitVec.ofNat 64 (off+k)).toNat ∧
    (a.out+BitVec.ofNat 64 (off+k)).toNat < a.out.toNat+16
  rw [add_toNat _ _ (by omega)]
  omega

theorem body_footprints (a : Showcase.Spec.Args) (s : Showcase.State)
    (hn : a.src.toNat+a.n+64 < 2^64) (h0 : s.x 0 = a.src) (hp : (s.x 1).toNat ≤ a.n) :
    Footprints a spaceBody s ∧ Footprints a identBody s := by
  have hz : s.x 1 = BitVec.ofNat 64 (s.x 1).toNat := by simp
  have hload : Span (sourceRegion a) (s.x 0+s.x 1) 16 := by
    rw [h0,hz]
    simpa using source_span a hn (s.x 1).toNat 0 16 hp (by decide)
  have hnext : Span (sourceRegion a) (s.x 0+s.x 1+1) 16 := by
    rw [h0,hz]
    exact source_span a hn (s.x 1).toNat 1 16 hp (by decide)
  have hone : (1#12).setWidth 64 = (1 : Addr) := rfl
  constructor
  · simpa only [spaceBody,advance,Showcase.block,List.foldr,i,Footprints,Footprint,
      eval,Showcase.Instr.eval,Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,
      Showcase.State.setV,if_pos rfl,↓reduceIte,true_and,and_true] using hload
  · simpa only [identBody,alpha,advance,Showcase.block,List.foldr,i,Footprints,Footprint,
      eval,Showcase.Instr.eval,Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,
      Showcase.State.setV,imm,hone,↓reduceIte,true_and,and_true] using And.intro hload hnext

theorem starts_footprints (a : Showcase.Spec.Args) (s : Showcase.State)
    (hn : a.src.toNat+a.n+64 < 2^64) (h0 : s.x 0 = a.src) (hp : (s.x 1).toNat ≤ a.n) :
    Footprints a starts s := by
  have hload : Span (sourceRegion a) (s.x 0+s.x 1) 1 := by
    have hz : s.x 1 = BitVec.ofNat 64 (s.x 1).toNat := by simp
    rw [h0,hz]
    simpa using source_span a hn (s.x 1).toNat 0 1 hp (by decide)
  simpa [starts,Showcase.block,i,Footprints,Footprint,eval,Showcase.Instr.eval,
    Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,Span,Showcase.Width.bytes] using hload

theorem emit_footprints (a : Showcase.Spec.Args) (s : Showcase.State)
    (hn : a.out.toNat+16 < 2^64) (h2 : s.x 2 = a.out) : Footprints a emit s := by
  have hfirst := output_span a hn 0 8 (by decide)
  have hlast := output_span a hn 8 8 (by decide)
  simpa [emit,Showcase.block,i,imm,Footprints,Footprint,eval,Showcase.Instr.eval,
    Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,Showcase.Width.bytes,h2] using
    And.intro hfirst hlast

end Validator.Lower
