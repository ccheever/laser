import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Inputs

/-!
[observed] Adapted from `Simulation/Expressions/SlotGeometry.lean`; S3 remains unchanged.
[inferred] Checked slot separation is lifted from natural offsets to actual
nonwrapping frame byte addresses. Temporary slots are separated from permanent
homes/descriptors/results/LR, older temporaries and the host-save header.
-- @ref LLP 0002.003#34-producers — evaluation spills cannot change observable runtime storage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def permanent (layout : FunctionFrame) : List Nat :=
  layout.homes.map (·.offset) ++ layout.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) ++
    layout.results ++ [layout.savedLink]

def Separate (base : Addr) (left right : Nat) : Prop :=
  ∀ i, i < 8 → ∀ j, j < 8 →
    base+BitVec.ofNat 64 left+BitVec.ofNat 64 i ≠ base+BitVec.ofNat 64 right+BitVec.ofNat 64 j

theorem separated_offsets (base : Addr) (extent left right : Nat)
    (hw : base.toNat+extent ≤ 2^64) (hl : left+8 ≤ extent) (hr : right+8 ≤ extent)
    (hs : left+8 ≤ right ∨ right+8 ≤ left) : Separate base left right := by
  intro i hi j hj he
  have hiw : base.toNat+(left+i) < 2^64 := by omega
  have hjw : base.toNat+(right+j) < 2^64 := by omega
  have hn := congrArg BitVec.toNat he
  rw [BitVec.add_assoc,← BitVec.ofNat_add,BitVec.add_assoc,← BitVec.ofNat_add,
    Lower.add_toNat base (left+i) hiw,Lower.add_toNat base (right+j) hjw] at hn
  omega

theorem permanent_mem (layout : FunctionFrame) (off : Nat) (h : off ∈ permanent layout) : off ∈ layout.slots := by
  simp only [permanent,List.mem_append,List.mem_singleton] at h
  simp only [FunctionFrame.slots,List.mem_append,List.mem_singleton]
  rcases h with h | h
  · exact Or.inl (Or.inl h)
  · exact Or.inr h

private theorem slot_pair (layout : FunctionFrame)
    (h : layout.slots.Pairwise (fun a b => a+8 ≤ b ∨ b+8 ≤ a)) :
    ∀ off ∈ permanent layout, ∀ temp ∈ layout.temporaries, off+8 ≤ temp ∨ temp+8 ≤ off := by
  let prefix_ := layout.homes.map (·.offset) ++
    layout.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) ++ layout.results
  have hs : (prefix_ ++ layout.temporaries ++ [layout.savedLink]).Pairwise
      (fun a b => a+8 ≤ b ∨ b+8 ≤ a) := h
  obtain ⟨hprefix,_,hlr⟩ := List.pairwise_append.mp hs
  obtain ⟨_,_,htemp⟩ := List.pairwise_append.mp hprefix
  intro off ho temp ht
  change off ∈ prefix_ ++ [layout.savedLink] at ho
  rcases List.mem_append.mp ho with ho | ho
  · exact htemp off ho temp ht
  · have same : off = layout.savedLink := List.mem_singleton.mp ho
    subst off
    exact (hlr temp (List.mem_append_right _ ht) layout.savedLink (by simp)).symm

private theorem pairwise_symmetric {α : Type} {rel : α → α → Prop} (xs : List α)
    (hs : ∀ x y, rel x y → rel y x) (h : xs.Pairwise rel)
    (x y : α) (hx : x ∈ xs) (hy : y ∈ xs) (hne : x ≠ y) : rel x y := by
  induction xs with
  | nil => cases hx
  | cons head tail ih =>
    obtain ⟨hh,ht⟩ := List.pairwise_cons.mp h
    rcases List.mem_cons.mp hx with he | hxt
    · subst x
      rcases List.mem_cons.mp hy with he | hyt
      · exact False.elim (hne he.symm)
      · exact hh y hyt
    · rcases List.mem_cons.mp hy with he | hyt
      · subst y
        exact hs head x (hh x hxt)
      · exact ih ht hxt hyt

theorem temp_permanent_separate (p : Program) (candidate : AllocationCandidate)
    (ha : AllocationValid p candidate) (a : EntryInput) (hw : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (current layout : FunctionFrame) (hc : current ∈ candidate.frames) (hl : layout ∈ candidate.frames)
    (temp : Nat) (ht : temp ∈ current.temporaries) (off : Nat) (ho : off ∈ permanent layout) :
    Separate a.frames (layout.offset+off) (current.offset+temp) := by
  have hcb := ha.2.2.1 current hc
  have hlb := ha.2.2.1 layout hl
  have hslottemp : temp ∈ current.slots := by simp [FunctionFrame.slots,ht]
  have hleft := allocation_slot_bound p candidate ha layout hl off (permanent_mem layout off ho)
  have hright := allocation_slot_bound p candidate ha current hc temp hslottemp
  apply separated_offsets a.frames p.entry.frameBytes _ _ hw hleft hright
  by_cases he : layout = current
  · subst layout
    have hs := slot_pair current hcb.2.2.2.2.2.2.1 off ho temp ht
    omega
  · have hs := pairwise_symmetric candidate.frames (fun _ _ h => h.symm) ha.2.2.2 layout current hl hc he
    have hoff := (hlb.2.2.2.2.2.1 off (permanent_mem layout off ho)).2
    have htemp := (hcb.2.2.2.2.2.1 temp hslottemp).2
    omega

theorem allocation_home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (home : Home) (hh : home ∈ layout.homes) : home.ty ≠ .lane128 := by
  have hm : layout.function ∈ p.functions.map (·.name) := by
    rw [← h.allocation.1]
    exact List.mem_map.mpr ⟨layout,hl,rfl⟩
  obtain ⟨fn,hfn,hname⟩ := List.mem_map.mp hm
  have hf := (h.allocation.2.2.1 layout hl).2.2.2.2.2.2.2.1 fn hfn hname
  obtain ⟨decl,hd,_,htype⟩ := (hf.2.2.1 home hh).2.1
  have hnone := List.any_eq_false.mp (R4.compiled_shape p candidate image h.compiled).2 fn hfn
  have hdnone : ¬ (decl.ty == .lane128) = true := List.any_eq_false.mp (Bool.eq_false_iff.mpr hnone) decl hd
  intro he
  rw [← htype,he] at hdnone
  exact hdnone rfl

#print axioms temp_permanent_separate
#print axioms allocation_home_scalar
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
