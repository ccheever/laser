import SShape.Split.Values.MemoryRows

-- @ref LLP 0002.003#34-producers — preserve live ordinary values across PC-only control and track BL's new LR separately.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

theorem control_view (instruction : Instr) (supported : SClean.RegisterControl.supported instruction = true)
    (state : Arm64.State) (q : Nat) : view (Arm64.exec instruction state) q = view state q := by
  cases instruction <;> simp only [SClean.RegisterControl.supported] at supported <;> try contradiction <;> try rfl
  case branch link off => cases link <;> first | rfl | contradiction
  all_goals simp only [Arm64.exec] <;> rfl

theorem control_no_stores (instruction : Instr) (supported : SClean.RegisterControl.supported instruction = true)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> first | rfl | contradiction

theorem control_link (instruction : Instr) (supported : SClean.RegisterControl.supported instruction = true)
    (state : Arm64.State) : (Arm64.exec instruction state).x 30 = state.x 30 := by
  cases instruction <;> simp only [SClean.RegisterControl.supported] at supported <;> try contradiction <;> try rfl
  case branch link off => cases link <;> first | rfl | contradiction
  all_goals simp only [Arm64.exec] <;> rfl

theorem control_data (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target)
    (before after : List Nat) (equal : LiveEq before source.machine target.machine)
    (carried : ∀ q ∈ after, q ∈ before) (left right : Instr)
    (leftControl : SClean.RegisterControl.supported left = true) (rightControl : SClean.RegisterControl.supported right = true) :
    DataAfter run (Word.exec left source) (Word.exec right target) ∧
      LiveEq after (Word.exec left source).machine (Word.exec right target).machine := by
  refine ⟨?_,?_⟩
  · apply frame_fields run index source target _ _ pair
      (no_store_frame left source (control_no_stores left leftControl source.machine))
      (no_store_frame right target (control_no_stores right rightControl target.machine))
    change Links.Tagged run.a.imageBase (run.target.machine.x 30)
      ((Arm64.exec left source.machine).x 30) ((Arm64.exec right target.machine).x 30)
    rw [control_link left leftControl,control_link right rightControl]
    exact pair.link
  · intro q member
    change view (Arm64.exec left source.machine) q = view (Arm64.exec right target.machine) q
    rw [control_view left leftControl,control_view right rightControl]
    exact equal q (carried q member)

theorem call_data (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (ordinary : special index = false)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (after : List Nat) (carried : Carry index after) (noLink : ∀ q ∈ after, q ≠ 30)
    (offset : Addr) (actual : Certificate.source index = .branch true offset) :
    DataAfter run (Word.exec (.branch true offset) source)
      (Word.exec (.branch true (Certificate.displacement index offset)) target) ∧
    LiveEq after (Word.exec (.branch true offset) source).machine
      (Word.exec (.branch true (Certificate.displacement index offset)) target).machine := by
  have definitions := fixed_defs index bound
  rw [actual] at definitions
  have defs : (demand index).defs = [30] := of_decide_eq_true definitions
  refine ⟨?_,?_⟩
  · apply frame_fields run index source target _ _ pair (no_store_frame _ source rfl) (no_store_frame _ target rfl)
    change Links.Tagged run.a.imageBase (run.target.machine.x 30) (source.machine.pc+4) (target.machine.pc+4)
    exact Links.call_tagged _ _ source.machine target.machine index bound
      ((site_facts index bound).ordinary ordinary).1 pair.sourcePC pair.targetPC
  · change LiveEq after {source.machine.writeX 30 (source.machine.pc+4) with pc := source.machine.pc+offset}
      {target.machine.writeX 30 (target.machine.pc+4) with pc := target.machine.pc+Certificate.displacement index offset}
    apply live_write _ _ source.machine target.machine 30 _ _ false false equal
    · intro q member different
      apply carried q member
      rw [defs]
      simp only [List.mem_singleton]
      exact different
    · intro _ member
      exact False.elim (noLink 30 member rfl)

end SShape.Split.Values
