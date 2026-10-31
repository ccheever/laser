import SClean.Split.Values.Source.Proof

/-! [inferred] A private-frame scope monitor, retained for both reads and writes.
It is weaker than the compiler's proved source access class and stronger than
ordinary safety. Only the fixed borrowed cells may be touched indirectly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive private-home provenance from actual prefixes.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Classified (frame : Addr) (event : Lower.Access) : Prop :=
  (∀ byte, byte < event.bytes →
    ¬ (frame.toNat ≤ (event.addr+BitVec.ofNat 64 byte).toNat ∧
      (event.addr+BitVec.ofNat 64 byte).toNat < frame.toNat+25904)) ∨
  (event.bytes = 8 ∧ ∃ offset ∈ SPromote.Context.proposal.taken,
    event.addr = frame+BitVec.ofNat 64 offset)

def Primitive (frame : Addr) (instruction : Instr) (s : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory _ _ _ 6 _ => True
  | _ => ∀ event ∈ Lower.accesses instruction s.machine, Classified frame event

def Path (frame : Addr) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,s => Primitive frame instruction s ∧ Path frame rest (Word.exec instruction s)

theorem append (frame : Addr) (left right : List Instr) (s : FragmentV1Machine.State) :
    Path frame (left++right) s ↔ Path frame left s ∧ Path frame right (Word.execute left s) := by
  induction left generalizing s with
  | nil => simp [Path,Word.execute]
  | cons instruction rest ih => simp [Path,Word.execute,ih,and_assoc]

theorem weaken (frame code : Addr) (event : Lower.Access)
    (classified : SPromote.AccessClass.Classified frame code SPromote.Context.proposal.taken event) :
    Classified frame event := by
  rcases classified with data | borrowed
  · exact Or.inl (fun byte bound => (data byte bound).1)
  · exact Or.inr borrowed

theorem primitive_of_events (frame : Addr) (instruction : Instr) (s : FragmentV1Machine.State)
    (events : ∀ event ∈ Lower.accesses instruction s.machine, Classified frame event) :
    Primitive frame instruction s := by
  unfold Primitive
  split
  · trivial
  · exact events

end SDscan.Split.HelperIdent.FrameScope
