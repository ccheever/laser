import SPromote.CopyMachine
import SPromote.TargetCheck
import SPromote.Context
import SPromote.OriginShape
import SPromote.Points

/-!
[inferred] Typed save/reload candidates are checked against both the symbolic
frame-switch copies and the exact target instructions. Modulo constructors are
untrusted proposals until the pair and instruction checks succeed.
-- @ref LLP 0002.003#118-s4-the-route — bind concrete sequential transfers to the timed image.
-/
namespace SPromote.Transfers
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def register (location : Nat) : Fin 31 := ⟨location%31,Nat.mod_lt _ (by decide)⟩
def slot (location : Nat) : Fin 3238 := ⟨((location-100000)/8)%3238,Nat.mod_lt _ (by decide)⟩
def saves (index : Nat) : List (Copy 3238) :=
  (Target.callAt index).map (fun location => .store (register (Static.plan location)) (slot location))
def reloads (index : Nat) : List (Copy 3238) :=
  (Target.callAt index).map (fun location => .load (register (Static.plan location)) (slot location))

def siteCheck (index : Nat) : Bool :=
  decide ((saves index).map Copy.pair = Context.saves index) &&
  decide ((reloads index).map Copy.pair = Context.reloads index) &&
  (reloads index).all (fun operation => decide operation.baseSafe) &&
  (saves index++reloads index).all (fun operation => !OriginShape.allowed operation.pair.1) &&
  (saves index).zipIdx.all (fun (operation,offset) =>
    decide (Target.instructionAt (Target.point index+offset) = operation.instruction)) &&
  (reloads index).zipIdx.all (fun (operation,offset) =>
    decide (Target.instructionAt (Target.returnLanding index+offset) = operation.instruction))

theorem all_sites_checked : Target.calls.all (fun site => siteCheck site.index) = true := by decide +kernel

theorem site_checked (site : Target.CallSite) (member : site ∈ Target.calls) : siteCheck site.index = true :=
  List.all_eq_true.mp all_sites_checked site member

theorem any_site_checked (index : Nat) : siteCheck index = true := by
  cases found : Target.calls.find? (fun site => site.index == index) with
  | none =>
    have empty : Target.callAt index = [] := by simp only [Target.callAt,found,Option.map_none,Option.getD_none]
    simp only [siteCheck,saves,reloads,Context.saves,Context.reloads,empty,List.map_nil,
      List.append_nil,List.all_nil,List.zipIdx_nil,decide_true,Bool.true_and]
  | some site =>
    have member := List.mem_of_find?_eq_some found
    have predicate : (site.index == index) = true := @List.find?_some Target.CallSite (fun candidate => candidate.index == index) site Target.calls found
    have key : site.index = index := beq_iff_eq.mp predicate
    rw [←key]
    exact site_checked site member

theorem saves_base_safe (index : Nat) : ∀ operation ∈ saves index, operation.baseSafe := by
  intro operation member
  obtain ⟨location,_,rfl⟩ := List.mem_map.mp member
  trivial

theorem save_length (index : Nat) : (saves index).length = (Target.callAt index).length := by
  simp only [saves,List.length_map]

theorem reload_length (index : Nat) : (reloads index).length = (Target.callAt index).length := by
  simp only [reloads,List.length_map]

#print axioms all_sites_checked
#print axioms Points.point_bounds
end SPromote.Transfers
