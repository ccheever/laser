import SDscan.Split.Line.BaselineStore
import SDscan.Split.Line.BaselineSegments

/-! [observed] Source-only frame classification adapted from the locally
available helper monitor. [inferred] Its stronger store path is reconstructed
from this lane's independent scalar predecessor, without another row import.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain all named descriptor homes, beyond the two root homes.
-/
namespace SDscan.Split.Line.ScalarTyping
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

namespace FrameScope
def Classified (frame : Addr) (event : Lower.Access) : Prop :=
  (∀ byte, byte < event.bytes →
    ¬(frame.toNat ≤ (event.addr+BitVec.ofNat 64 byte).toNat ∧
      (event.addr+BitVec.ofNat 64 byte).toNat < frame.toNat+25904)) ∨
  (event.bytes = 8 ∧ ∃ offset ∈ SPromote.Context.proposal.taken, event.addr = frame+BitVec.ofNat 64 offset)

theorem weaken (frame code : Addr) (event : Lower.Access)
    (classified : SPromote.AccessClass.Classified frame code SPromote.Context.proposal.taken event) : Classified frame event := by
  rcases classified with data | borrowed
  · exact Or.inl (fun byte bound => (data byte bound).1)
  · exact Or.inr borrowed
end FrameScope

namespace WriteScope
def Primitive (frame : Addr) (instruction : Instr) (source : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory false _ _ rn _ => if rn = 6 then True else
      ∀ event ∈ Lower.accesses instruction source.machine, FrameScope.Classified frame event
  | _ => True
def Path (frame : Addr) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source => Primitive frame instruction source ∧ Path frame rest (Word.exec instruction source)
theorem append (frame : Addr) (head tail : List Instr) (source : FragmentV1Machine.State) :
    Path frame (head++tail) source ↔ Path frame head source ∧ Path frame tail (Word.execute head source) := by
  induction head generalizing source with
  | nil => simp only [List.nil_append,Word.execute,Path,true_and]
  | cons first rest ih => simp only [List.cons_append,Path,Word.execute,ih,and_assoc]

theorem no_store (frame : Addr) (code : List Instr) (source : FragmentV1Machine.State)
    (checked : code.all Baseline.noStore = true) : Path frame code source := by
  induction code generalizing source with
  | nil => trivial
  | cons first rest ih =>
    have cert := Bool.and_eq_true_iff.mp checked
    refine ⟨?_,ih (Word.exec first source) cert.2⟩
    cases first <;> try trivial
    case memory load size rt rn mode => cases load <;> first | trivial | contradiction

theorem pure_path (frame : Addr) (code : List Instr) (source : FragmentV1Machine.State)
    (checked : code.all SPromote.PureSound.supported = true) : Path frame code source := by
  apply no_store frame code source
  apply List.all_eq_true.mpr
  intro instruction member
  have eligible := List.all_eq_true.mp checked instruction member
  cases instruction <;> first | rfl | contradiction

end WriteScope
end SDscan.Split.Line.ScalarTyping
