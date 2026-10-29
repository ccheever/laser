import SShape.Split.Values.RegularControl
import SShape.Split.Values.RegularValues
import SShape.Split.Values.MachineAfter

-- @ref LLP 0002.003#34-producers — advance the live machine invariant by one ordinary actual instruction.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point demands

def finalLive : List Nat := exitLive.filter (fun q => q != 30)

 theorem ordinary_no_link (index q : Nat) (member : q ∈ ordinaryLive index) : q ≠ 30 :=
  bne_iff_ne.mp (List.mem_filter.mp member).2

 theorem regular_step (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (ordinary : special index = false)
    (atBoundary : boundary index = true) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source index) source.machine, AccessAllowed source event)
    (monitor : Monitor.Footprint run.a (Certificate.source index) source ∧
      Monitor.Return run.a (run.target.machine.x 30) (Certificate.source index) source) :
    (∃ next, next < 4419 ∧ boundary next = true ∧
      MachinePair run next (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target) ∧
      LiveEq (ordinaryLive next) (Word.exec (Certificate.source index) source).machine (Word.exec (Checker.relocated index) target).machine) ∨
    (RootAfter run index (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target) ∧
      LiveEq finalLive (Word.exec (Certificate.source index) source).machine (Word.exec (Checker.relocated index) target).machine) := by
  rcases regular_control run index source target pair bound ordinary equal monitor.2 with graph | root
  · obtain ⟨next,member,sourcePC,targetPC⟩ := graph
    have values := regular_values run index source target pair bound ordinary equal (ordinaryLive next)
      (next_carry index next bound member) (fun q member => ordinary_no_link next q member) safe monitor.1
    exact Or.inl ⟨next,(site_facts index bound).bounds next member,boundary_next index bound atBoundary ordinary next member,
      machine_after run index next source target pair bound values.1 sourcePC targetPC,values.2⟩
  · have carried : Carry index finalLive := by
      intro q member unwritten
      have inside := List.mem_filter.mp member
      exact List.mem_filter.mpr ⟨(site_facts index bound).exit_carry root.1 q inside.1 unwritten,inside.2⟩
    have values := regular_values run index source target pair bound ordinary equal finalLive carried
      (fun q member => bne_iff_ne.mp (List.mem_filter.mp member).2) safe monitor.1
    exact Or.inr ⟨root,values.2⟩

#print axioms regular_step
end SShape.Split.Values
