import SShape.Split.Memory.ScalarRules
import SShape.Split.Memory.DemandExtra

-- @ref LLP 0002.003#34-producers — control changes no ordinary payloads; calls separately introduce actual relocated link origins.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def controlKind : Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

theorem control_defs (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (allowed : controlKind (Certificate.source i) = true) : (Demand.row i).defs = [] := by
  have found := Demand.ordinary_effects i bound outside normal
  have mapped := congrArg (Option.map Prod.snd) found
  cases word : Certificate.source i <;> rw [word] at allowed mapped
  all_goals simp only [controlKind] at allowed
  all_goals try contradiction
  case branch link off =>
    cases link <;> change some [] = some (Demand.row i).defs at mapped
    all_goals exact (Option.some.inj mapped).symm
  case branchReg r ret =>
    rw [Demand.return_effects r ret] at mapped
    exact (Option.some.inj mapped).symm
  all_goals
    change some [] = some (Demand.row i).defs at mapped
    exact (Option.some.inj mapped).symm

theorem control_after (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : Arm64.State) (shared : Shared i source target)
    (allowed : controlKind (Certificate.source i) = true) :
    After i (Arm64.exec (Certificate.source i) source) (Arm64.exec (Checker.relocated i) target) := by
  have defs := control_defs i bound outside normal allowed
  change SPromote.PureSound.EqualInputs ((Demand.row i).live++(Demand.row i).defs) _ _
  rw [defs,List.append_nil]
  constructor
  · intro q member
    have notLink : q.val ≠ 30 := by
      rcases Demand.live_data i bound q.val member with physical | flags <;> omega
    have before := shared.1 q member
    cases word : Certificate.source i <;> rw [word] at allowed
    all_goals simp only [controlKind] at allowed
    all_goals try contradiction
    case branch link off =>
      cases link <;> simp [Checker.relocated,word,Arm64.exec,Arm64.State.writeX,notLink,before]
    all_goals simp [Checker.relocated,word,Arm64.exec,Arm64.State.writeX,notLink,before]
  · intro member
    have before := shared.2 member
    cases word : Certificate.source i <;> rw [word] at allowed
    all_goals simp only [controlKind] at allowed
    all_goals try contradiction
    case branch link off =>
      cases link <;> simp [Checker.relocated,word,Arm64.exec,Arm64.State.writeX,before]
    all_goals simp [Checker.relocated,word,Arm64.exec,Arm64.State.writeX,before]

theorem control_empty (i : Nat) (allowed : controlKind (Certificate.source i) = true) (source target : Arm64.State) :
    Arm64.Conformance.stores (Certificate.source i) source = [] ∧
      Arm64.Conformance.stores (Checker.relocated i) target = [] := by
  cases word : Certificate.source i <;> rw [word] at allowed
  all_goals simp only [controlKind] at allowed
  all_goals first | contradiction | (simp [Checker.relocated,word,Arm64.Conformance.stores])

theorem control_link_frames (i : Nat) (allowed : controlKind (Certificate.source i) = true)
    (noCall : ¬∃ off, Certificate.source i = .branch true off) (source target : Arm64.State) :
    (Arm64.exec (Certificate.source i) source).x 30 = source.x 30 ∧
      (Arm64.exec (Checker.relocated i) target).x 30 = target.x 30 := by
  cases word : Certificate.source i <;> rw [word] at allowed
  all_goals simp only [controlKind] at allowed
  all_goals try contradiction
  case branch link off =>
    cases link with
    | false => simp [Checker.relocated,word,Arm64.exec]
    | true => exact False.elim (noCall ⟨off,word⟩)
  all_goals simp [Checker.relocated,word,Arm64.exec]

theorem control_data (run : Run) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (allowed : controlKind (Certificate.source i) = true) :
    DataStep run i source target (Certificate.source i) (Checker.relocated i) := by
  have empty := control_empty i allowed source.machine target.machine
  refine ⟨SPromote.MemoryFrame.pair_frame _ source target _ _ pair.bytes
    (SPromote.MemoryFrame.no_stores _ _ source empty.1) (SPromote.MemoryFrame.no_stores _ _ target empty.2),?_,
    control_after i bound outside normal source.machine target.machine pair.shared allowed⟩
  by_cases called : ∃ off, Certificate.source i = .branch true off
  · obtain ⟨off,shape⟩ := called
    have width := (Demand.ordinary i bound outside normal).2.1
    have result := Links.call run source target i off (Certificate.displacement i off) bound width shape pair.sourcePC pair.targetPC pair.links
    simpa only [Checker.relocated,shape] using result
  · have frame := control_link_frames i allowed called source.machine target.machine
    exact Links.no_stores run source target _ _ pair.links frame.1 frame.2 empty.1 empty.2

end SShape.Split.Memory
