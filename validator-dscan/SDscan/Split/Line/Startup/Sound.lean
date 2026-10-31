import SDscan.Split.Line.Startup.Meaning

-- @ref LLP 0002.003#34-producers — prove the startup certificate sound from concrete instruction effects and home framing.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure Facts (a : EntryInput) (r : RootRow) (instruction : Instr) (source target : Arm64.State) : Prop where
  frame : ∀ q : Fin 31, q.val ∉ (effects instruction).2 → target.x q = source.x q
  homes : ∀ slot, 31 ≤ slot → slot < 33 →
    (∀ ref, action r instruction ≠ some (slot,ref)) → value a target slot = value a source slot
  assignment : ∀ slot ref, action r instruction = some (slot,ref) →
    slot < 33 ∧ ref ≤ 34 ∧ value a target slot = sourceValue a source ref

theorem erased (a : EntryInput) (r : RootRow) (size : r.size = 33) (source target : Arm64.State)
    (held : Holds a r source) (keys : List Nat)
    (frame : ∀ q : Fin 31, q.val ∉ keys → target.x q = source.x q)
    (homes : ∀ slot, 31 ≤ slot → slot < 33 → value a target slot = value a source slot) :
    Holds a (rootErase r keys) target := by
  intro slot inside
  rw [root_erase_at r size keys slot inside]
  by_cases written : slot < 31 ∧ slot ∈ keys
  · simp only [written,↓reduceIte]
    exact root_known_zero _ _
  · simp only [written,↓reduceIte]
    have same : value a target slot = value a source slot := by
      by_cases gp : slot < 31
      · simp only [value,gp,↓reduceDIte]
        exact frame ⟨slot,gp⟩ (fun member => written ⟨gp,member⟩)
      · exact homes slot (by omega) inside
    rw [same]
    exact held slot inside

theorem transfer_sound (a : EntryInput) (r : RootRow) (size : r.size = 33) (instruction : Instr)
    (source target : Arm64.State) (held : Holds a r source) (facts : Facts a r instruction source target) :
    Holds a (transfer r instruction) target := by
  unfold transfer
  cases assigned : action r instruction with
  | none =>
    exact erased a r size source target held _ facts.frame
      (fun slot lo hi => facts.homes slot lo hi (by intro ref; simp [assigned]))
  | some pair =>
    rcases pair with ⟨destination,ref⟩
    have fact := facts.assignment destination ref assigned
    intro slot inside
    by_cases equal : slot = destination
    · subst slot
      rw [root_at_set_same _ ((root_erase_size r _).trans size) destination fact.1,fact.2.2]
      exact source_known a r source held ref fact.2.1
    · rw [root_at_set_other _ slot destination equal,root_erase_at r size _ slot inside]
      by_cases written : slot < 31 ∧ slot ∈ (effects instruction).2
      · simp only [written,↓reduceIte]
        exact root_known_zero _ _
      · simp only [written,↓reduceIte]
        have same : value a target slot = value a source slot := by
          by_cases gp : slot < 31
          · simp only [value,gp,↓reduceDIte]
            exact facts.frame ⟨slot,gp⟩ (fun member => written ⟨gp,member⟩)
          · apply facts.homes slot (by omega) inside
            intro other impossible
            rw [assigned] at impossible
            have same := Option.some.inj impossible
            exact equal (congrArg Prod.fst same).symm
        rw [same]
        exact held slot inside

theorem step_checked (a : EntryInput) (i j : Nat) (bound : i < 76) (instruction : Instr)
    (actual : codeAt i = some instruction) (edge : j ∈ next i instruction) (source target : Arm64.State)
    (held : Holds a (row i) source) (facts : Facts a (row i) instruction source target) : Holds a (row j) target := by
  have cert := List.all_eq_true.mp checked i (List.mem_range.mpr bound)
  simp only [check,actual,Bool.and_eq_true] at cert
  have size : (row i).size = 33 := of_decide_eq_true cert.1
  have successor := List.all_eq_true.mp cert.2 j edge
  simp only [Bool.and_eq_true] at successor
  have after := transfer_sound a (row i) size instruction source target held facts
  intro slot inside
  exact root_known_subset _ _ _ _ (after slot inside)
    (of_decide_eq_true (List.all_eq_true.mp successor.2 slot (List.mem_range.mpr inside)))

theorem initial_holds (run : Run 3) : Holds run.a initial (Reference.state 3 run.a run.target).machine := by
  intro slot inside tag bit
  have patterns : ∀ slot : Fin 33, ∀ tag : Fin 4,
      (rootAt initial slot.val).getLsbD tag.val = true → slot.val = 5 ∧ tag.val = 1 := by decide +kernel
  obtain ⟨slotSame,tagSame⟩ := patterns ⟨slot,inside⟩ tag bit
  change slot = 5 at slotSame
  subst slot
  have scratch := run.machine.2.2.2.2.2.2.2.1
  change run.target.machine.x 5 = run.a.scratch at scratch
  change value run.a (Reference.state 3 run.a run.target).machine 5 = rootConstant (environment run.a) tag
  simp only [rootConstant,tagSame,environment]
  change run.target.machine.x 5 = run.a.scratch
  exact scratch

#print axioms step_checked
#print axioms initial_holds
end SDscan.Split.Line.Startup
