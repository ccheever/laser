import SShape.Split.Values.MemoryRows

-- @ref LLP 0002.003#34-producers — lift unchanged scalar instructions using their actual flags and live operand sets.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] demands Certificate.proposal Certificate.source

theorem pure_form (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (form : STune.Split.Values.instructionForm instruction = true) : STune.Split.Values.scalarForm instruction = true := by
  cases instruction <;> first | exact form | contradiction

theorem pure_hardware (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true) :
    hardwareEffects instruction = STune.Checker.effects instruction := by
  cases instruction <;> first | rfl | contradiction

theorem pure_no_stores (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> first | rfl | contradiction

theorem pure_no_writeback (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true) :
    SPromote.SummarySound.NoWriteback instruction := by
  cases instruction <;> first | trivial | contradiction

theorem scalar_row (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (after : List Nat) (carried : Carry index after)
    (instruction : Instr) (actual : Certificate.source index = instruction)
    (eligible : SPromote.PureSound.supported instruction = true) :
    DataAfter run (Word.exec instruction source) (Word.exec instruction target) ∧
      LiveEq after (Word.exec instruction source).machine (Word.exec instruction target).machine := by
  have form := (site_facts index bound).form
  rw [actual] at form
  have scalarForm := pure_form instruction eligible form
  cases raw : SPromote.Static.effects instruction with
  | none => simp only [STune.Split.Values.scalarForm,raw] at scalarForm; contradiction
  | some summary =>
    simp only [STune.Split.Values.scalarForm,raw,Bool.and_eq_true] at scalarForm
    have effects := (site_facts index bound).effects
    rw [actual,pure_hardware instruction eligible] at effects
    simp only [STune.Checker.effects,raw,Bind.bind,Option.bind,Pure.pure,Option.some.injEq,Prod.mk.injEq] at effects
    have input (q : Nat) (member : q ∈ summary.uses) : q ∈ ordinaryLive index := by
      have ordinary : q < 34 ∧ q ≠ 30 := of_decide_eq_true (List.all_eq_true.mp scalarForm.1 q member)
      apply List.mem_filter.mpr
      refine ⟨(site_facts index bound).uses q ?_,bne_iff_ne.mpr ordinary.2⟩
      rw [←effects.1]
      exact List.mem_filter.mpr ⟨member,decide_eq_true ordinary.1⟩
    have carry (q : Nat) (member : q ∈ after) (unwritten : q ∉ summary.definitions) : q ∈ ordinaryLive index := by
      apply carried q member
      rw [←effects.2]
      exact fun present => unwritten (List.mem_filter.mp present).1
    have noLink : 30 ∉ summary.definitions := by
      intro member
      have facts : 30 ≠ 6 ∧ 30 ≠ 30 ∧ 30 ≠ 33 := of_decide_eq_true (List.all_eq_true.mp scalarForm.2 30 member)
      exact facts.2.1 rfl
    have left := SPromote.SummarySound.register_frame instruction summary raw (pure_no_writeback instruction eligible)
      source.machine 30 noLink
    have right := SPromote.SummarySound.register_frame instruction summary raw (pure_no_writeback instruction eligible)
      target.machine 30 noLink
    refine ⟨?_,scalar_live _ _ instruction summary source.machine target.machine equal raw eligible input carry pair.stack⟩
    apply frame_fields run index source target _ _ pair
      (no_store_frame instruction source (pure_no_stores instruction eligible source.machine))
      (no_store_frame instruction target (pure_no_stores instruction eligible target.machine))
    change Links.Tagged run.a.imageBase (run.target.machine.x 30)
      ((Arm64.exec instruction source.machine).x 30) ((Arm64.exec instruction target.machine).x 30)
    rw [left,right]
    exact pair.link

end SShape.Split.Values
