import SClean.Split.Control.Relocated

/-!
[inferred] Reachable returns use the checked saved-link origin, yielding
either a matched internal continuation or the common caller's host return.
-- @ref LLP 0002.003#34-producers — distinguish terminal host return from an internal saved-link continuation.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Links.proposal Position.source Position.target Position.point Position.kept

theorem return_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (context index : Nat) (bound : index < 8985)
    (row : Demand.Row) (rowContext : row.context = context) (rowIndex : row.index = index)
    (source : Position.source index = .branchReg 30 true)
    (valid : DemandSound.Valid row (.branchReg 30 true))
    (origins : Origins run context index sources target)
    (checked : Links.rowCheck (Links.atRow context index) row = true) :
    Routed run row (fun placement => Word.exec (.branchReg 30 true) (sources placement)) (optional (selected index) target) ∨
      Finished run (fun placement => Word.exec (.branchReg 30 true) (sources placement)) (optional (selected index) target) := by
  have selectedEq := selected_return index bound 30 true source
  have known := ReturnSelection.checked _ row checked origins.reachable (by rw [rowIndex]; exact source)
  rw [rowContext] at known
  have mapped := fun placement => ReturnSelection.mapped (BitVec.ofNat 64 placement.val) run.a.imageBase
    (host run) run.a.frames _ (sources placement).machine target.machine _
    (origins.source placement) origins.target known
  cases parentFound : (Demand.frame context).parent with
  | none =>
    right
    refine ⟨?_,?_⟩
    · intro placement
      simpa only [Word.exec,optional,parentFound,Option.map_none,Option.getD_none,↓reduceIte] using (mapped placement).1
    · rw [selectedEq]
      simpa only [Word.exec,optional,parentFound,Option.map_none,Option.getD_none,↓reduceIte] using (mapped ⟨run.base,run.space⟩).2
  | some parent =>
    obtain ⟨parentContext,call⟩ := parent
    left
    refine ⟨(parentContext,call+1),?_,?_,?_⟩
    · apply checked_successor row _ valid
      change (parentContext,call+1) ∈ (match (Demand.frame row.context).parent with
        | some (context,index) => [(context,index+1)] | none => [])
      rw [rowContext,parentFound]
      exact List.mem_singleton_self _
    · intro placement
      simpa only [Word.exec,optional,parentFound,Option.map_some,Option.getD_some,show call+1 ≠ 0 by omega,↓reduceIte] using (mapped placement).1
    · rw [selectedEq]
      simpa only [Word.exec,optional,parentFound,Option.map_some,Option.getD_some,show call+1 ≠ 0 by omega,↓reduceIte] using (mapped ⟨run.base,run.space⟩).2

theorem call_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (index : Nat) (bound : index < 8985)
    (pc : PCs run index sources target) (rowIndex : row.index = index) (offset : Addr)
    (source : Position.source index = .branch true offset)
    (valid : DemandSound.Valid row (.branch true offset))
    (child : Nat) (childFound : Demand.child row.context row.index = some child) :
    Routed run row (fun placement => Word.exec (.branch true offset) (sources placement))
      (optional (selected index) target) := by
  have selectedEq := (selected_branch index bound true offset source).2
  have destination := destination_checked index offset (branch_shape index bound true offset source).2
  let next := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have mapped := fun placement => MappedControl.branch (BitVec.ofNat 64 placement.val) run.a.imageBase
    index next offset (sources placement).machine target.machine true (pc.1 placement) pc.2 destination.2 destination.1
  refine ⟨(child,next),?_,(fun placement => (mapped placement).1),?_⟩
  · apply checked_successor row _ valid
    change (child,next) ∈ (match Demand.child row.context row.index with
      | some child => [(child,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)] | none => [])
    rw [childFound,rowIndex]
    exact List.mem_singleton_self _
  · rw [selectedEq]
    exact (mapped ⟨run.base,run.space⟩).2

#print axioms return_route
#print axioms call_route
end SClean.Split.Control
