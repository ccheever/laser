import SDscan.Split.InlineIdent.Origins.StepCore
import SDscan.Split.InlineIdent.Origins.StepHomes
import SDscan.Split.InlineIdent.Origins.NodeFacts
import SDscan.Split.InlineIdent.Origins.EncodedBounds

/-! [inferred] An actual scalar step preserves the decoded origin invariant.
-- @ref LLP 0002.003#34-producers — assemble checked instruction forms and separately proved memory provenance.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_step_holds (a : EntryInput) (host : Addr) (number : Nat) (facts : OriginState)
    (atNode : originState number = some facts) (bound : number < 4938)
    (s : FragmentV1Machine.State) (holds : facts.Holds a host s)
    (base : s.machine.x 6 = a.frames) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (small : a.n+64 < 2^64)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*(originRow number).index))
    (classified : ∀ size rt rn mode,
      SShape.Certificate.target (originRow number).index = .memory false size rt rn mode → rn ≠ 6 →
      FrameClass a.frames (Arm64.address s.machine rn mode).1 size.bytes) :
    (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts).Holds a host
      (Word.exec (SShape.Certificate.target (originRow number).index) s) := by
  have node := origin_node_facts number bound facts atNode
  have form := origin_form_checked (originRow number).index node.indexBound
  have arithmetic := origin_arithmetic_form (originRow number).index node.indexBound
  apply origin_holds_of_core a host _ _
    (origin_step_core a host facts s holds _ _ form arithmetic base small pc)
  exact origin_step_homes a host facts s.machine holds.2.2.1 ⟨holds.1,holds.2.1⟩
    (origin_node_homes_valid number facts node) _ _ (Bool.and_eq_true_iff.mp form).1
    (origin_memory_form _ node.indexBound) arithmetic base nowrap
    (origin_gp_frame_bounds number facts atNode) classified

#print axioms origin_step_holds
end SDscan.Split.InlineIdent
