import SDscan.Split.Line.RootAction
import SDscan.Split.Line.RootChecks

/-! [inferred] Sound use of the finite root certificate requires concrete
semantic evidence for the instruction, the root homes and the actual edge.
No such evidence is silently inferred from the existence of a source run.
-- @ref LLP 0002.003#34-producers — separate certificate checking from its dynamic premises.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem root_zero_constant (a : EntryInput) : RootKnown a 8 0 := by
  intro tag bit
  have only : ∀ t : Fin 4, (8#4).getLsbD t.val = true → t.val = 3 := by decide +kernel
  have last := only tag bit
  simp only [rootConstant,last]

theorem root_source_known (a : EntryInput) (row : RootRow) (state : Arm64.State)
    (held : RootHolds a row state) (ref : Nat) (bound : ref ≤ 33) :
    RootKnown a (rootSourceMask row ref) (rootSourceValue a state ref) := by
  by_cases zero : ref = 33
  · simp only [rootSourceMask,rootSourceValue,zero,↓reduceIte]
    exact root_zero_constant a
  · simp only [rootSourceMask,rootSourceValue,zero,↓reduceIte]
    exact held ref (by omega)

structure RootStepFacts (a : EntryInput) (instruction : Instr) (source target : Arm64.State) : Prop where
  frame : ∀ r : Fin 31, r.val ∉ (effects instruction).2 → target.x r = source.x r
  homes : ∀ slot, 31 ≤ slot → slot < 33 →
    (∀ ref, rootAction instruction ≠ some (slot,ref)) →
    rootValue a target slot = rootValue a source slot
  assignment : ∀ slot ref, rootAction instruction = some (slot,ref) →
    slot < 33 ∧ ref ≤ 33 ∧ rootValue a target slot = rootSourceValue a source ref

theorem root_transfer_sound (a : EntryInput) (row : RootRow) (size : row.size = 33)
    (instruction : Instr) (source target : Arm64.State) (held : RootHolds a row source)
    (facts : RootStepFacts a instruction source target) :
    RootHolds a (rootTransfer instruction row) target := by
  rw [root_transfer_action]
  cases action : rootAction instruction with
  | none =>
    change RootHolds a (rootErase row (effects instruction).2) target
    exact root_erase_sound a row size source target held _ facts.frame
      (fun slot lo hi => facts.homes slot lo hi (by intro ref; simp [action]))
  | some pair =>
    rcases pair with ⟨destination,ref⟩
    have assigned := facts.assignment destination ref action
    intro slot inside
    change RootKnown a (rootAt ((rootErase row (effects instruction).2).set! destination (rootSourceMask row ref)) slot)
      (rootValue a target slot)
    by_cases equal : slot = destination
    · subst slot
      rw [root_at_set_same _ ((root_erase_size row _).trans size) destination assigned.1,
        assigned.2.2]
      exact root_source_known a row source held ref assigned.2.1
    · rw [root_at_set_other _ slot destination equal,root_erase_at row size _ slot inside]
      by_cases written : slot < 31 ∧ slot ∈ (effects instruction).2
      · simp only [written,↓reduceIte]
        exact root_known_zero a _
      · simp only [written,↓reduceIte]
        have same : rootValue a target slot = rootValue a source slot := by
          by_cases gp : slot < 31
          · simp only [rootValue,gp,↓reduceDIte]
            exact facts.frame ⟨slot,gp⟩ (fun member => written ⟨gp,member⟩)
          · apply facts.homes slot (by omega) inside
            intro other impossible
            rw [action] at impossible
            have same := Option.some.inj impossible
            exact equal (congrArg Prod.fst same).symm
        rw [same]
        exact held slot inside

theorem root_step_checked (a : EntryInput) (index next : Nat) (bound : index < 4423)
    (instruction : Instr) (actual : codeAt index = some instruction)
    (edge : next ∈ successors demandData.calls index instruction)
    (source target : Arm64.State) (held : RootHolds a (rootRow index) source)
    (facts : RootStepFacts a instruction source target) : RootHolds a (rootRow next) target := by
  have checked := root_checked index bound
  simp only [rootCheck,actual,Bool.and_eq_true] at checked
  have rowSize : (rootRow index).size = 33 := of_decide_eq_true checked.1
  have successor := List.all_eq_true.mp checked.2 next edge
  simp only [Bool.and_eq_true] at successor
  have subset := successor.2
  apply root_holds_weaken a (rootTransfer instruction (rootRow index)) (rootRow next) target
    (root_transfer_sound a _ rowSize instruction source target held facts)
  intro slot inside
  exact of_decide_eq_true (List.all_eq_true.mp subset slot (List.mem_range.mpr inside))

theorem root_line_values (a : EntryInput) (state : Arm64.State)
    (held : RootHolds a (rootRow 76) state) :
    state.x 9 = BitVec.ofNat 64 a.n ∧
    state.mem.readLE (a.frames+18944) 8 = BitVec.ofNat 64 a.n ∧
    state.mem.readLE (a.frames+19616) 8 = a.source := by
  have length := held 9 (by decide) 0
  have homeLength := held 31 (by decide) 0
  have pointer := held 32 (by decide) 1
  rw [root_line_masks.1] at length
  rw [root_line_masks.2.1] at homeLength
  rw [root_line_masks.2.2] at pointer
  exact ⟨length rfl,homeLength rfl,pointer rfl⟩

#print axioms root_step_checked
#print axioms root_line_values
end SDscan.Split.Line
