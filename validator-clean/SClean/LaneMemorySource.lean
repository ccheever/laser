import SClean.LaneTransition
import SClean.MemorySource

/-! [inferred] Invert successful lane statements using their real guards.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover sixteen-byte source premises from actual interpreter transitions.
-/
namespace SClean.LaneMemorySource
open Validator Showcase.FragmentV1 Lower.FragmentV1
open Simulation.Statements (bind_ok)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem load (p : Program) (c next : Config) (destination name : Name) (offset : Expr) (check : Check)
    (performed : performStmt p c (.loadLane destination name offset check) = .ok (.next next)) :
    ∃ b address written, laneAddress p c.frame c.state name offset false = .ok (b,address,true) ∧
      c.frame.write c.state destination (.lane128 (c.state.mem.readLE address 16)) = .ok written ∧
      next = {c with state := recordAccess written b LaneTransition.laneField address false check.site} := by
  simp only [performStmt] at performed
  obtain ⟨⟨b,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp performed
  cases ok with
  | false => simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest; cases rest
  | true =>
    simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
    obtain ⟨written,write,result⟩ := (bind_ok _ _ _).mp rest
    exact ⟨b,address,written,accessed,write,(Transition.next.inj (Except.ok.inj result)).symm⟩

theorem store (p : Program) (c next : Config) (name : Name) (offset expr : Expr) (check : Check)
    (performed : performStmt p c (.storeLane name offset expr check) = .ok (.next next)) :
    ∃ b address value, laneAddress p c.frame c.state name offset true = .ok (b,address,true) ∧
      eval c.frame c.state expr = .ok value ∧ Ty.lane128.accepts value = true ∧
      next = {c with state := Hoare.storedState c.state b LaneTransition.laneField address value check.site} := by
  simp only [performStmt] at performed
  obtain ⟨⟨b,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp performed
  cases ok with
  | false => simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest; cases rest
  | true =>
    simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
    obtain ⟨value,evaluated,result⟩ := (bind_ok _ _ _).mp rest
    cases typed : Ty.lane128.accepts value with
    | false => simp only [typed,Bool.not_false,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind] at result; cases result
    | true =>
      simp only [typed,Bool.not_true,Bool.false_eq_true,↓reduceIte] at result
      exact ⟨b,address,value,accessed,evaluated,typed,(Transition.next.inj (Except.ok.inj result)).symm⟩

#print axioms load
#print axioms store
end SClean.LaneMemorySource
