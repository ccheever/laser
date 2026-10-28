import SPromote.Context

/-!
[inferred] Shared consumers of the finite context certificate. Each lemma is
parametric in the row and machine-word stores; there is no per-site semantic
proof and no assumption that a native checker produced a trustworthy answer.
-- @ref LLP 0002.003#118-s4-the-route — compose checked demand, frame switches and successor placement.
-/
namespace SPromote.ContextSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Context Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem placement_valid (row : Context.Row) (checked : placementCheck row = true) :
    Liveness.Valid (plan row.context)
      ⟨row.live,row.uses,row.definitions,[]⟩ row.out := by
  apply Liveness.check_sound
  exact checked

theorem edge_subset (row : Context.Row) (checked : edgeCheck row = true)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    ∀ location ∈ (rowAt next.1 next.2).live, location ∈ row.out := by
  have all := List.all_eq_true.mp checked next member
  simp only [Bool.and_eq_true] at all
  intro location live
  exact List.contains_iff_mem.mp (List.all_eq_true.mp all.2 location live)

theorem successor_related (row : Context.Row) (checked : edgeCheck row = true)
    (next : Nat × Nat) (member : next ∈ row.successors)
    (source target : Store Nat Value) (nextPlan : Nat → Nat)
    (related : Related nextPlan row.out source target) :
    Related nextPlan (rowAt next.1 next.2).live source target :=
  related_mono nextPlan _ _ source target (edge_subset row checked next member) related

theorem live_reads (row : Context.Row) (source target : Store Nat Value)
    (checked : placementCheck row = true)
    (related : Related (plan row.context) row.live source target) :
    row.uses.map source = (row.uses.map (plan row.context)).map target :=
  reads_eq _ _ _ source target (placement_valid row checked).inputsLive related

theorem single_write (row : Context.Row) (source target : Store Nat Value)
    (destination : Nat) (left right : Value) (shape : row.definitions = [destination])
    (checked : placementCheck row = true)
    (related : Related (plan row.context) row.live source target)
    (demanded : destination ∈ row.out → left = right) :
    Related (plan row.context) row.out (write source destination left)
      (write target (plan row.context destination) right) := by
  have valid := placement_valid row checked
  apply Transfer.write_demand _ _ _ _ _ destination left right related
  · intro q member different
    apply valid.carriedLive q member
    simpa only [shape,List.mem_singleton] using different
  · exact valid.writesSafe destination (by simp [shape])
  · exact demanded

theorem no_write (row : Context.Row) (source target : Store Nat Value)
    (shape : row.definitions = []) (checked : placementCheck row = true)
    (related : Related (plan row.context) row.live source target) :
    Related (plan row.context) row.out source target := by
  apply related_mono _ _ _ source target _ related
  intro q member
  exact (placement_valid row checked).carriedLive q member (by simp [shape])

theorem call_transfer (row : Context.Row) (offset : Addr) (next : Nat)
    (selected : child row.context row.index = some next)
    (checked : switchCheck row (.branch true offset) = true)
    (source target : Store Nat Value)
    (related : Related (plan row.context) row.out source target) :
    Related (plan next) row.out source (Transfer.execute (saves row.index) target) := by
  have valid : Transfer.check (plan row.context) (plan next) row.out (saves row.index) = true := by
    change (match child row.context row.index with
      | some next => Transfer.check (plan row.context) (plan next) row.out (saves row.index)
      | none => false) = true at checked
    rw [selected] at checked
    exact checked
  exact Transfer.checked (plan row.context) (plan next) row.out (saves row.index) source target valid related

theorem return_transfer (row : Context.Row) (parent call : Nat)
    (selected : (frame row.context).parent = some (parent,call))
    (checked : switchCheck row (.branchReg 30 true) = true)
    (source target : Store Nat Value)
    (related : Related (plan row.context) row.out source target) :
    Related (plan parent) row.out source (Transfer.execute (reloads call) target) := by
  have valid : Transfer.check (plan row.context) (plan parent) row.out (reloads call) = true := by
    change (match (frame row.context).parent with
      | some (parent,index) => Transfer.check (plan row.context) (plan parent) row.out (reloads index)
      | none => true) = true at checked
    rw [selected] at checked
    exact checked
  exact Transfer.checked (plan row.context) (plan parent) row.out (reloads call) source target valid related

#print axioms single_write
#print axioms call_transfer
#print axioms return_transfer
end SPromote.ContextSound
