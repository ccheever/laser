/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/TerminalStep.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.TerminalFacts

/-!
[inferred] Execute source-terminal copies while retaining the saved external
return. The finite check supplies every next-origin fact.
-- @ref LLP 0002.003#118-s4-the-route — discharge terminal pointer preservation with shared copy semantics.
-/
namespace SClean.Split.Values.Source.TerminalStep
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem copy_pc (operation : CopyMachine.Copy 3238) (state : Arm64.State) :
    (Arm64.exec operation.instruction state).pc = state.pc+4 := by
  cases operation with
  | store input slot => rw [CopyMachine.Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg (6 : Fin 31) from rfl,Recipe.store_offset _ .x _ _ _ (by decide)]
  | load destination slot => rw [CopyMachine.Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg (6 : Fin 31) from rfl,Recipe.load_offset _ .x _ _ _ (by decide)]
  | move destination input => rw [CopyMachine.Copy.instruction,Recipe.move_correct]

theorem checked (index : Nat) (lower : 1578 ≤ index) (upper : index < 1599) : TerminalFacts.nextCheck index = true := by
  have member : index-1578 ∈ List.range 21 := List.mem_range.mpr (by omega)
  have checked := List.all_eq_true.mp TerminalFacts.next_checked (index-1578) member
  have equal : 1578+(index-1578) = index := by omega
  simpa only [equal] using checked

theorem next (frame code host : Addr) (index : Nat) (source : FragmentV1Machine.State)
    (lower : 1578 ≤ index) (upper : index < 1599) (base : source.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (pc : source.machine.pc = (code+72)+BitVec.ofNat 64 (4*index))
    (origins : Links.Holds (Links.sourceValue (code+72) host) frame (Links.atRow 0 index) source.machine) :
    (Word.exec (Context.sourceInstruction index) source).machine.pc = (code+72)+BitVec.ofNat 64 (4*(index+1)) ∧
    (Word.exec (Context.sourceInstruction index) source).machine.x 6 = frame ∧
    Links.Holds (Links.sourceValue (code+72) host) frame (Links.atRow 0 (index+1))
      (Word.exec (Context.sourceInstruction index) source).machine := by
  have checked := checked index lower upper
  unfold TerminalFacts.nextCheck at checked
  simp only [Bool.and_eq_true] at checked
  cases found : Pointers.classify (Abstract.atIndex index) (Context.sourceInstruction index) with
  | none => simp only [found,Bool.false_eq_true,and_false] at checked
  | some rule =>
    have rules := checked.2
    simp only [found,Bool.and_eq_true] at rules
    have shape := rules.1.1
    have kind := rules.1.2
    have carries := rules.2
    have finish (afterState : LinksSound.Describes (Links.sourceValue (code+72) host)
        (rule.after (TerminalFacts.origin index))
        (WordView.view 3238 frame (Arm64.exec (Context.sourceInstruction index) source.machine))) :
        Links.Holds (Links.sourceValue (code+72) host) frame (Links.atRow 0 (index+1))
          (Arm64.exec (Context.sourceInstruction index) source.machine) := by
      intro location tag known
      have member := AbstractSound.lookup_member location tag _ known
      have follows := List.all_eq_true.mp carries (location,tag) member
      exact afterState location tag (beq_iff_eq.mp follows)
    cases rule with
    | copy operation =>
      have actual : Context.sourceInstruction index = operation.instruction := of_decide_eq_true shape
      have safe : operation.baseSafe := of_decide_eq_true kind
      have afterState : LinksSound.Describes (Links.sourceValue (code+72) host)
          ((Pointers.Rule.copy operation).after (TerminalFacts.origin index))
          (WordView.view 3238 frame (Arm64.exec operation.instruction source.machine)) := by
        rw [CopyMachine.view_copy frame 3238 source.machine operation base nowrap]
        exact LinksSound.copy_describes _ _ _ operation.pair.1 operation.pair.2 origins
      refine ⟨?_,?_,?_⟩
      · change (Arm64.exec _ source.machine).pc = _
        rw [actual,copy_pc,pc]
        exact Recipe.advance_add (code+72) index 1
      · change (Arm64.exec _ source.machine).x 6 = frame
        rw [actual,CopyMachine.copy_base source.machine operation safe,base]
      · apply finish
        rw [actual]
        exact afterState
    | control =>
      have actual : Context.sourceInstruction index = .branch false 4 := of_decide_eq_true kind
      refine ⟨?_,?_,?_⟩
      · change (Arm64.exec _ source.machine).pc = _
        rw [actual]
        change source.machine.pc+4 = _
        rw [pc]
        exact Recipe.advance_add (code+72) index 1
      · change (Arm64.exec _ source.machine).x 6 = frame
        rw [actual]
        exact base
      · apply finish
        intro location tag known
        change (if location = 30 then none else Abstract.lookup location (TerminalFacts.origin index).known) = some tag at known
        split at known
        · contradiction
        · rw [actual]
          exact origins location tag known
    | generate destination input literal => simp only [Bool.false_eq_true] at kind
    | pure effects => simp only [Bool.false_eq_true] at kind
    | adr destination offset => simp only [Bool.false_eq_true] at kind
    | load size destination rn offset => simp only [Bool.false_eq_true] at kind
    | store size input rn offset => simp only [Bool.false_eq_true] at kind

theorem free (index : Nat) (lower : 1578 ≤ index) (upper : index ≤ 1599) : EntryScope.free (Context.sourceInstruction index) = true := by
  by_cases last : index = 1599
  · rw [last,TerminalFacts.last_code]
    rfl
  · exact (by
      have check := checked index lower (by omega)
      simp only [TerminalFacts.nextCheck,Bool.and_eq_true] at check
      exact check.1)

#print axioms next
end SClean.Split.Values.Source.TerminalStep
