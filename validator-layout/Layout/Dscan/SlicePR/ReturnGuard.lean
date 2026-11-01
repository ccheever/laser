import Layout.Dscan.SlicePR.Domain
import SDscan.Split.Line.SourceFlow

/-! [inferred] Actual return provenance excludes entry into the pool-load interior.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve control provenance alongside read-byte domains.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def critical : List Nat := [2336,2337,2338]

def ReturnGuard (a : EntryInput) (i : Instr) (s : FragmentV1Machine.State) : Prop :=
  ∀ index ∈ critical, ∀ rn returned, i = .branchReg rn returned →
    (Word.exec i s).machine.pc ≠ a.imageBase+BitVec.ofNat 64 (4*index)

def JointGuard (a : EntryInput) (i : Instr) (s : FragmentV1Machine.State) : Prop :=
  ReadGuard a i s ∧ ReturnGuard a i s

def noReturn : Instr → Bool | .branchReg .. => false | _ => true

theorem guard_of_noReturn (a : EntryInput) (i : Instr) (s : FragmentV1Machine.State)
    (checked : noReturn i = true) : ReturnGuard a i s := by
  intro index member rn returned actual
  subst i
  contradiction

theorem joint_noReturn (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State)
    (checked : code.all noReturn = true) (reads : PolicyPath (ReadGuard a) code s) :
    PolicyPath (JointGuard a) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    exact ⟨⟨reads.1,guard_of_noReturn a i s parts.1⟩,ih _ parts.2 reads.2⟩

theorem calls_not_critical : demandData.calls.all (fun call => decide (call+1 ∉ critical)) = true := by
  decide +kernel

theorem origin_not_critical (run : Run 3) (value : Addr) (index : Nat) (member : index ∈ critical)
    (origin : ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) value) :
    value ≠ run.a.imageBase+BitVec.ofNat 64 (4*index) := by
  have bound : index ≤ 4423 := by simp only [critical,List.mem_cons,List.not_mem_nil,or_false] at member; omega
  intro same
  rcases origin with external | ⟨call,present,internal⟩
  · exact host_not_index run index bound (external.symm.trans same)
  · have equal := index_unique run.a.imageBase (call+1) index (call_bound call present) bound
      (internal.symm.trans same)
    exact (of_decide_eq_true (List.all_eq_true.mp calls_not_critical call present)) (equal ▸ member)

end Layout.Dscan.SlicePR
