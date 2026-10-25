import Validator.Showcase.LexerLeaf.Simple.MemoryCommon

/-!+[observed] The single frozen pool consists of 309 numeric digits (Program.lean).
[inferred] These facts connect the selected pool placement to real initialized
memory without assuming that an arbitrary same-name placement was selected.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — immutable threshold digits.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

variable {f : Frame} {n : Name} {b : Buffer}

def thresholdPool : Constant :=
  match LaserFragment.program.constants with
  | p::_ => p
  | [] => ⟨"missing",[],1⟩

theorem threshold_constants : lexerS3.constants = [thresholdPool] := rfl
theorem threshold_name : thresholdPool.name = "$threshold" := rfl
theorem threshold_length : thresholdPool.bytes.length = 309 := rfl
theorem threshold_alignment : thresholdPool.alignment = 1 := rfl

def poolDigit (i : Nat) : Byte := (thresholdPool.bytes[i]?).getD 0

theorem pool_digits : thresholdPool.bytes.all (fun b => b.toNat ≤ 9) = true := by decide

theorem poolDigit_bound (i : Nat) : (poolDigit i).toNat ≤ 9 := by
  unfold poolDigit
  cases he : thresholdPool.bytes[i]? with
  | none => decide
  | some b =>
    exact of_decide_eq_true (List.all_eq_true.mp pool_digits b (List.mem_of_getElem? he))

theorem thresholdValue_digit (i : Nat) : thresholdValue i = 48+(poolDigit i).toNat := rfl

theorem poolDigit_default (i : Nat) (hi : 309 ≤ i) : poolDigit i = 0 := by
  unfold poolDigit
  rw [List.getElem?_eq_none (by simpa only [threshold_length] using hi)]
  rfl

theorem buffer_member (h : f.buffer n = .ok b) : b ∈ f.buffers := by
  unfold Frame.buffer at h
  cases he : f.buffers.find? (·.name == n) with
  | none => simp [he,Option.toExcept] at h
  | some d =>
    simp [he,Option.toExcept] at h
    subst d
    exact List.mem_of_find?_eq_some he

/-- The selected placement, not the merely existential placement in `Pool`,
determines both the descriptor and the memory-byte equality. -/
theorem threshold_context (h : Pool a c) : ∃ base,
    c.frame.buffer "$threshold" = .ok ⟨"$threshold","$threshold",.constant,base,309,"u8",false⟩ ∧
    (Region.mk "$threshold" .constant base 309 1 false) ∈ entryRegions lexerS3 a ∧
    (Region.mk "$threshold" .constant base 309 1 false).NoWrap ∧
    (∀ i, i < 309 → c.state.initialized (base+BitVec.ofNat 64 i) = true) ∧
    (∀ i, i < 309 → c.state.mem (base+BitVec.ofNat 64 i) = poolDigit i) := by
  rcases h with ⟨ctx,placement,hplacement,hname,hbuffer⟩
  have hpools := ctx.1.2.2.2.2.2.2.2.2.2
  simp only [poolsMatch,threshold_constants,List.all_cons,List.all_nil,Bool.and_true,
    threshold_name] at hpools
  simp only [Bool.and_eq_true] at hpools
  have hp := hpools.2
  cases hselected : a.pools.find? (·.name == "$threshold") with
  | none => simp [hselected] at hp
  | some selected =>
    simp only [hselected] at hp
    let region : Region := ⟨"$threshold",.constant,selected.base,309,1,false⟩
    have hregions : poolRegions lexerS3 a = [region] := by
      simp [poolRegions,threshold_constants,threshold_name,hselected,threshold_length,
        threshold_alignment,region]
    obtain ⟨_,original,horiginal,heq,_⟩ := ctx.2.2.1 _ (buffer_member hbuffer)
    have hidentity := congrArg Buffer.region heq
    have hbase := congrArg Buffer.base heq
    simp only [entryBuffers,hregions,List.mem_append,List.map_cons,List.map_nil,List.mem_cons,
      List.mem_nil_iff,or_false,or_assoc] at horiginal
    have hbase' : placement.base = selected.base := by
      rcases horiginal with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
        simp_all [lexerS3,withFrameBytes,region]
    rw [hbase'] at hbuffer
    have hmember : region ∈ entryRegions lexerS3 a := by
      unfold entryRegions
      rw [hregions]
      exact List.mem_append_right _ (List.mem_cons_self)
    have hwrap := (ctx.1.2.2.2.2.2.2.1 region hmember).1
    refine ⟨selected.base,hbuffer,hmember,hwrap,?_,?_⟩
    · intro i hi
      apply ctx.2.2.2
      apply List.any_eq_true.mpr
      refine ⟨region,hmember,?_⟩
      have hn : selected.base.toNat+309 ≤ 2^64 := hwrap
      have hib : i < 2^64 := by omega
      have hab : selected.base.toNat+i < 2^64 := by omega
      have ha : (selected.base+BitVec.ofNat 64 i).toNat = selected.base.toNat+i := by
        simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hib,Nat.mod_eq_of_lt hab]
      simp only [region,Bool.not_false,Bool.true_and,ha,decide_eq_true_eq,Bool.and_eq_true]
      constructor <;> omega
    · intro i hi
      have hil : i < thresholdPool.bytes.length := by simpa [threshold_length] using hi
      have hget := List.getElem?_eq_getElem hil
      have hzip : (thresholdPool.bytes[i],i) ∈ thresholdPool.bytes.zipIdx :=
        List.mk_mem_zipIdx_iff_getElem?.mpr hget
      have hb := List.all_eq_true.mp hp _ hzip
      have hb : c.state.mem (selected.base+BitVec.ofNat 64 i) = thresholdPool.bytes[i] := by
        exact beq_iff_eq.mp hb
      simpa only [poolDigit,hget,Option.getD_some] using hb

#print axioms threshold_context
end Validator.Showcase.FragmentV1.Lexer.Simple
