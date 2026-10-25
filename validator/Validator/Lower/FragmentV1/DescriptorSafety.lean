import Validator.Lower.FragmentV1.DescriptorInit
import Validator.Lower.FragmentV1.CompactSafety

/-!
[inferred] Every derived descriptor read is justified by a captured source
slot, and every target store is justified by its allocation bound. The proof
permits arbitrary old target bytes and materialized frame offsets.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — physical ingress establishes, rather than assumes, private initialization.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
namespace DescriptorInit
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

private theorem store_after (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (prefix_ : List Arm64.Instr) (target : Nat)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ht : target+8 ≤ p.entry.frameBytes) (hs : Word.Safe prefix_ s)
    (hb : (Word.execute prefix_ s).machine.x 6 = a.frames) :
    Word.Safe (prefix_++compactMemoryAt false .x 0 6 target) s := by
  apply (Word.safe_append _ _ s).mpr
  refine ⟨hs,compactSlot_safe p a _ 0 target false hb ?_ hn ht (by simp)⟩
  simpa only [Word.execute_entry] using hm

theorem Op.safe (op : Op) (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (hb : s.machine.x 6 = a.frames) (hm : frameRegion p a ∈ s.entry.regions)
    (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64) (ht : op.target+8 ≤ p.entry.frameBytes)
    (hbound : ∀ source, op.source = some source → source+8 ≤ p.entry.frameBytes)
    (hinit : ∀ source, op.source = some source → SlotInitialized s (a.frames+BitVec.ofNat 64 source)) :
    Word.Safe op.code s := by
  cases op with
  | constant target value =>
    apply store_after p a s (compactConstant 0 value) target hm hn ht (compactConstant_safe _ _ s)
    rw [Word.execute_machine]
    exact (compactConstant_other s.machine 0 6 value (by decide)).trans hb
  | copy target source =>
    apply store_after p a s (compactMemoryAt true .x 0 6 source) target hm hn ht
      (compactSlot_safe p a s 0 source true hb hm hn (hbound source rfl) (fun _ => hinit source rfl))
    rw [Word.execute_machine]
    exact (compactMemoryAt_load_other s.machine .x 0 6 6 source (by decide) (by decide) (by decide)).trans hb
  | add target source delta =>
    let prefix_ := compactMemoryAt true .x 0 6 source ++ compactConstant 1 delta ++ [Recipe.add 0 0 1]
    have hs : Word.Safe prefix_ s := by
      apply (Word.safe_append _ _ s).mpr
      refine ⟨?_,add_safe _ _ _ _⟩
      apply (Word.safe_append _ _ s).mpr
      exact ⟨compactSlot_safe p a s 0 source true hb hm hn (hbound source rfl)
        (fun _ => hinit source rfl),compactConstant_safe _ _ _⟩
    apply store_after p a s prefix_ target hm hn ht hs
    rw [Word.execute_machine]
    simpa [prefix_, Recipe.add_correct, compactConstant_other, compactMemoryAt_load_other] using hb

theorem safe (ops : List Op) (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (hb : s.machine.x 6 = a.frames) (hm : frameRegion p a ∈ s.entry.regions)
    (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ht : ∀ op ∈ ops, op.target+8 ≤ p.entry.frameBytes)
    (hbound : ∀ op ∈ ops, ∀ source, op.source = some source → source+8 ≤ p.entry.frameBytes)
    (hinit : ∀ op ∈ ops, ∀ source, op.source = some source →
      SlotInitialized s (a.frames+BitVec.ofNat 64 source)) : Word.Safe (code ops) s := by
  induction ops generalizing s with
  | nil => trivial
  | cons head rest ih =>
    rw [code_cons]
    apply (Word.safe_append _ _ s).mpr
    refine ⟨head.safe p a s hb hm hn (ht head (by simp))
      (hbound head (by simp)) (hinit head (by simp)), ?_⟩
    refine ih (Word.execute head.code s) ?_ ?_
      (fun op ho => ht op (by simp [ho]))
      (fun op ho source hs => hbound op (by simp [ho]) source hs) ?_
    · rw [Word.execute_machine]
      exact (head.base s.machine).trans hb
    · simpa only [Word.execute_entry] using hm
    · intro op ho source hs j hj
      exact Word.execute_initialized _ _ _ (hinit op (by simp [ho]) source hs j hj)

#print axioms Op.safe
#print axioms safe
end DescriptorInit
end Recipe
end Validator.Lower.FragmentV1
