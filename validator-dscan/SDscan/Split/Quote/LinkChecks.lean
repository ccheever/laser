import SDscan.Split.Quote.LinkFrame

/-! [observed] Validate every LR action and every call continuation against
the exact predecessor data, including the replaced identifier regions.
-- @ref LLP 0002.003#34-producers — check saved-link forms rather than assuming an ABI summary for internal calls.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem link_chunks : ∀ chunk : Fin 69, linkChunk chunk.val = true := by decide +kernel

theorem link_point (i : Nat) (bound : i < 4359) : linkPointCheck i = true := by
  have chunks := link_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  simpa only [show 64*(i/64)+i%64 = i by omega] using cell

theorem linkSlot_form (instruction : Instr) (load : Bool) (off : Addr)
    (actual : linkSlot instruction = some (load,off)) : instruction = .memory load .x 30 6 (.offset off) := by
  cases instruction <;> simp only [linkSlot] at actual <;> try contradiction
  case memory other size rt base mode =>
    cases size <;> cases mode <;> simp only [linkSlot] at actual <;> try contradiction
    split at actual
    · rename_i accepted
      obtain ⟨target,frame⟩ := Bool.and_eq_true_iff.mp accepted
      have t : rt = 30 := beq_iff_eq.mp target
      have b : base = 6 := beq_iff_eq.mp frame
      have pair := Option.some.inj actual
      have l := congrArg Prod.fst pair
      have o := congrArg Prod.snd pair
      simp only at l o
      subst rt; subst base; subst other
      rw [o]
    · contradiction

#print axioms link_point
end SDscan.Split.Quote
