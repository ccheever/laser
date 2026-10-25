import Validator.Showcase.Utf8ProofBody

/-!
[inferred] Unconditional masked tail and the exact zero-extended x0 result.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — output includes the integer boolean.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt Validator.Utf8

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem finish_correct (f : Nat) (s : State) (hr : Ready s) : ∃ t,
    FragmentExt.exec f finish s = some t ∧ t.mem = s.mem ∧
    t.x 0 = if Lookup.allZero (s.v err ||| Lookup.incomplete (s.v 3)) then 1 else 0 := by
  let t := (FragmentExt.exec f finish s).getD s
  refine ⟨t,?_,?_,?_⟩
  · simp [t,finish,FragmentExt.block,FragmentExt.exec,i]
  · simp [t,finish,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
      Showcase.Instr.eval,State.setV,State.setX]
  · have hmax := hr.2.2.2.2.2.2.2
    dsimp [maxBytes] at hmax
    simp [t,finish,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
      Showcase.Instr.eval,VecOp.eval,State.setV,State.setX,err,inc,maxBytes,hmax,
      Cond.eval32,eq,Arg.eval,imm,Utf8Layer.fmov_byte]
    have hm : vgt (s.v 3) maxTable = Lookup.incomplete (s.v 3) := by
      rw [max_eq]; rfl
    simp only [hm,Utf8Layer.umax_w32_zero]
    rfl

def tail : FragmentExt.Stmt := FragmentExt.block [loads,tailMasks,checkFour,finish]

theorem tail_correct (f : Nat) (s : State) (r : Nat) (hr : Ready s)
    (hx : s.x 1 = BitVec.ofNat 64 r) (hb : r < 64) : ∃ t,
    FragmentExt.exec f tail s = some t ∧ t.mem = s.mem ∧
    t.x 0 = if Accept s (tailBytes s.mem (s.x 0) r) then 1 else 0 := by
  obtain ⟨u,hu,hux,hum,hur,hu0,hu1,hu2,hu3,hup,hue,hui⟩ := loads_correct f s hr
  obtain ⟨v,hv,hvx,hvm,hvr,hvs,hvp,hve,hvi⟩ := tailMasks_correct f u r hur (by rw [hux,hx])
  have v0 : v.v 0 = maskedLoad s.mem (s.x 0) r 0 := by
    simpa [maskedLoad,hu0] using hvs 0
  have v1 : v.v 1 = maskedLoad s.mem (s.x 0) r 16 := by
    simpa [maskedLoad,hu1] using hvs 1
  have v2 : v.v 2 = maskedLoad s.mem (s.x 0) r 32 := by
    simpa [maskedLoad,hu2] using hvs 2
  have v3 : v.v 3 = maskedLoad s.mem (s.x 0) r 48 := by
    have hh := hvs (⟨3,by decide⟩ : Fin 4)
    change v.v 3 = u.v 3 &&& vgt (splat (BitVec.ofNat 8 r)) (indexTable 48) at hh
    simpa [maskedLoad,hu3] using hh
  obtain ⟨w,hw,hwx,hwm,hwr,hwe,hws⟩ := checkFour_correct f v hvr
  obtain ⟨t,ht,htm,ht0⟩ := finish_correct f w hwr
  have hlast := hws 3 (Or.inl (by decide))
  refine ⟨t,?_,htm.trans (hwm.trans (hvm.trans hum)),?_⟩
  · simp [tail,FragmentExt.block,FragmentExt.exec,hu,hv,hw,ht]
  · rw [ht0,hlast,hwe,Utf8Layer.zero_or,block_done]
    have hh := four_scan (v.v err) (v.v prev) (v.v 0) (v.v 1) (v.v 2) (v.v 3) []
    simp only [scanByte,List.append_nil] at hh
    rw [hh]
    rw [hve,hue,hvp,hup,v0,v1,v2,v3,tail_load_bytes s.mem (s.x 0) r hb]
    rfl

end Validator.Showcase.Utf8Program
