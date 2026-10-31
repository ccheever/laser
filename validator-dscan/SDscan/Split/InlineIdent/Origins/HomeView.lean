import SDscan.Split.InlineIdent.Origins.CoreView
import SDscan.Split.InlineIdent.Origins.WordMod

/-! [inferred] Non-storing abstract transfers retain the tracked home component.
-- @ref LLP 0002.003#34-producers — separate real memory framing from register bookkeeping.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_nonstore_homes (index : Nat) (instruction : Instr) (facts : OriginState)
    (nonstore : SShape.Split.Control.nonStoring instruction = true) :
    (originTransfer index instruction facts).homes = facts.homes := by
  unfold originTransfer
  split
  all_goals try simp only [origin_copy_gp_homes,origin_write_gp_homes,origin_default_homes]
  all_goals try rfl
  all_goals repeat' (first | (simp only [origin_copy_gp_homes,origin_write_gp_homes,origin_default_homes]; done) | (simp_all [SShape.Split.Control.nonStoring]; done) | split)

 theorem origin_nonstore_holds (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginHomesHold a host facts s.mem) (index : Nat) (instruction : Instr)
    (nonstore : SShape.Split.Control.nonStoring instruction = true) :
    OriginHomesHold a host (originTransfer index instruction facts) (Arm64.exec instruction s).mem := by
  intro home information member
  rw [origin_nonstore_homes index instruction facts nonstore] at member
  have memory : (Arm64.exec instruction s).mem = s.mem := by
    funext address
    apply Arm64.Conformance.exec_frame
    intro start width present
    rw [SShape.Split.Control.nonStoring_stores instruction nonstore s] at present
    contradiction
  rw [memory]
  exact holds home information member

#print axioms origin_nonstore_holds
end SDscan.Split.InlineIdent
