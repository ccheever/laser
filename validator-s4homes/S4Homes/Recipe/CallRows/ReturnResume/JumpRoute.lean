import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowSlice
import S4Homes.R3.ReadOnly

/-!
[observed] Port of S3 return-resumption control proof over configured executable syntax.
-- @ref LLP 0002.003#118-s4-the-route — retain exact continuation routes after widening homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
open Simulation.Frames (execute_no_stores)
open Simulation.Frames (lookup_function registerCode)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
def BranchAt (image : Image) (start finish : Nat) : Prop :=
  start % 4 = 0 ∧ image.intentions[start/4]? = some
    (.branch false (BitVec.ofInt 64 (Int.ofNat finish - Int.ofNat start)))

inductive JumpRoute (image : Image) : Nat → Nat → Prop where
  | refl (byte : Nat) : JumpRoute image byte byte
  | step {start middle finish : Nat} (branch : BranchAt image start middle) (tail : JumpRoute image middle finish) :
      JumpRoute image start finish

theorem JumpRoute.trans {image : Image} {start middle finish : Nat}
    (first : JumpRoute image start middle) (last : JumpRoute image middle finish) :
    JumpRoute image start finish := by
  induction first with
  | refl => exact last
  | step branch _ ih => exact .step branch (ih last)

theorem relative_jump_address (base : Addr) (start finish : Nat) :
    base + BitVec.ofNat 64 start + BitVec.ofInt 64 (Int.ofNat finish - Int.ofNat start) =
      base + BitVec.ofNat 64 finish := by
  have cast (n : Nat) : BitVec.ofInt 64 (Int.ofNat n) = BitVec.ofNat 64 n := BitVec.ofInt_natCast 64 n
  rw [Int.sub_eq_add_neg, BitVec.ofInt_add, BitVec.ofInt_neg, cast finish, cast start,
    ← BitVec.sub_eq_add_neg, BitVec.add_assoc, BitVec.add_comm (BitVec.ofNat 64 start), BitVec.sub_add_cancel]

theorem JumpRoute.run {image : Image} {start finish : Nat} (route : JumpRoute image start finish)
    (p : Program) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ R3.DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish := by
  induction route generalizing s with
  | refl => exact ⟨s, Word.Segment.refl image s, data, pc⟩
  | @step start middle finish branch tail ih =>
    let off := BitVec.ofInt 64 (Int.ofNat middle - Int.ofNat start)
    let next := Word.execute [.branch false off] s
    obtain ⟨ghost, related⟩ := data
    have snapshot : s.entry.input = a := related.snapshot.1
    have aligned : start % 4 = 0 := branch.1
    have located : Word.Located image [.branch false off] s := by
      refine ⟨⟨start/4, (List.getElem?_eq_some_iff.mp branch.2).1, branch.2, ?_⟩, trivial⟩
      rw [snapshot, show 4*(start/4) = start by omega]
      exact pc
    have segment : Word.Segment image s next := ⟨_, rfl, located, Word.safe_of_no_access _ s (by
      intro instruction member state
      have same := List.mem_singleton.mp member
      subst instruction
      rfl)⟩
    have initialized : next.initialized = s.initialized := execute_no_stores _ _ (by
      intro instruction member state
      have same := List.mem_singleton.mp member
      subst instruction
      rfl)
    have nextData : R3.DataRel p image a ir next :=
      R3.dataRel_readOnly p image a ir (withPC s ghost) next related rfl initialized rfl
        (fun _ _ _ _ _ _ => rfl) rfl rfl ⟨rfl, rfl, fun _ _ _ => rfl⟩
    have nextPC : next.machine.pc = a.imageBase + BitVec.ofNat 64 middle := by
      change s.machine.pc + off = _
      rw [pc]
      exact relative_jump_address _ _ _
    obtain ⟨t, remaining, finalData, finalPC⟩ := ih next nextData nextPC
    exact ⟨t, segment.trans remaining, finalData, finalPC⟩

def nodeTasks (source : ControlContext.Node) : List ControlPoint :=
  match source.source with
  | .endFunction => []
  | point => point :: source.tail

def FlowTarget (p : Program) (image : Image) (fn : Function) (tail : List ControlPoint) (start : Nat) : Prop :=
  ∃ source ∈ ControlContext.function fn, ∃ node ∈ image.nodes,
    node.function = fn.name ∧ node.path = source.path ∧ node.source = source.source ∧
    nodeTasks source = tail ∧ JumpRoute image start node.code.startByte

theorem FlowTarget.prepend {p : Program} {image : Image} {fn : Function} {tail : List ControlPoint}
    {start middle : Nat} (route : JumpRoute image start middle) (target : FlowTarget p image fn tail middle) :
    FlowTarget p image fn tail start := by
  obtain ⟨source, sourceMember, node, nodeMember, function, path, point, tasks, rest⟩ := target
  exact ⟨source, sourceMember, node, nodeMember, function, path, point, tasks, route.trans rest⟩

#print axioms JumpRoute.run

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
