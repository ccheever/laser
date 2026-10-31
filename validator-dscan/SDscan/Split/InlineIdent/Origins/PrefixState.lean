import SDscan.Split.InlineIdent.Origins.InitialShaped
import SDscan.Split.InlineIdent.Origins.Choose
import SDscan.Split.InlineIdent.Origins.Step
import SDscan.Split.InlineIdent.Origins.Locations

/-! [inferred] Interpret graph-node facts at an actual predecessor prefix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the initial origin state comes only from admission.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def OriginPrefix (a : EntryInput) (host : Addr) (s : FragmentV1Machine.State) : Prop :=
  ∃ number facts, number < 4938 ∧ originState number = some facts ∧ facts.Holds a host s ∧
    s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*(originRow number).index) ∧
    ∀ call ∈ (originRow number).context, call < 4359

def OriginPath (a : EntryInput) (host : Addr) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,s => OriginPrefix a host s ∧ OriginPath a host rest (Word.exec instruction s)

theorem origin_initial_node : originState 0 = some originInitial ∧
    (originRow 0).index = 0 ∧ (originRow 0).context = [] := by decide +kernel

theorem origin_prefix_initial (old : SShape.Run) :
    OriginPrefix old.a (old.target.machine.x 30) old.target := by
  refine ⟨0,originInitial,by decide,origin_initial_node.1,origin_initial_shaped old,?_,?_⟩
  · rw [origin_initial_node.2.1]
    exact old.entry.pc
  · rw [origin_initial_node.2.2]
    intro call member
    contradiction

theorem origin_shaped_outside (old : SShape.Run) (index : Nat) (bound : index < 4359) :
    old.a.imageBase+BitVec.ofNat 64 (4*index) ≠ old.target.machine.x 30 := by
  have code := Word.codePC_index lexerS3 SShape.shapedImage old.a SShape.shaped_placement old.entry.aligned
    (by rw [←old.entry.extent]; exact old.entry.noWrap) index
    (by rw [SShape.DecodeFacts.instruction_count]; exact bound)
  intro same
  rw [same] at code
  exact old.entry.returnOutside code.2.1

theorem origin_path_prefix (a : EntryInput) (host : Addr) (head tail : List Instr) (instruction : Instr)
    (s : FragmentV1Machine.State) (path : OriginPath a host (head++instruction::tail) s) :
    OriginPrefix a host (Word.execute head s) := by
  induction head generalizing s with
  | nil => exact path.1
  | cons first rest ih => exact ih (Word.exec first s) path.2

#print axioms origin_prefix_initial
end SDscan.Split.InlineIdent
