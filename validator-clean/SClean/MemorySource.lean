import SClean.CheckAccessTransition

/-!
[inferred] Invert successful interpreter memory statements through their
actual monadic branches. A next transition excludes a failed guard, and all
address/value facts below come from that executable statement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover positive source memory premises from real steps.
-/
namespace SClean.MemorySource
open Validator Showcase.FragmentV1 Lower.FragmentV1
open Simulation.Statements (bind_ok)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem load (p : Program) (c next : Config) (destination name fieldName : Name) (index : Expr) (check : Check)
    (performed : performStmt p c (.load destination name index fieldName check) = .ok (.next next)) :
    ∃ b field address written, accessAddress p c.frame c.state name index fieldName false = .ok (b,field,address,true) ∧
      c.frame.write c.state destination (field.ty.read c.state.mem address) = .ok written ∧
      next = {c with state := recordAccess written b field address false check.site} := by
  simp only [performStmt] at performed
  obtain ⟨⟨b,field,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp performed
  cases ok with
  | false => simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest; cases rest
  | true =>
    simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
    obtain ⟨written,write,result⟩ := (bind_ok _ _ _).mp rest
    exact ⟨b,field,address,written,accessed,write,(Transition.next.inj (Except.ok.inj result)).symm⟩

theorem store (p : Program) (c next : Config) (name fieldName : Name) (index expr : Expr) (check : Check)
    (performed : performStmt p c (.store name index fieldName expr check) = .ok (.next next)) :
    ∃ b field address value, accessAddress p c.frame c.state name index fieldName true = .ok (b,field,address,true) ∧
      eval c.frame c.state expr = .ok value ∧ field.ty.accepts value = true ∧
      next = {c with state := Hoare.storedState c.state b field address value check.site} := by
  simp only [performStmt] at performed
  obtain ⟨⟨b,field,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp performed
  cases ok with
  | false => simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest; cases rest
  | true =>
    simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
    obtain ⟨value,evaluated,result⟩ := (bind_ok _ _ _).mp rest
    cases typed : field.ty.accepts value with
    | false => simp only [typed,Bool.not_false,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind] at result; cases result
    | true =>
      simp only [typed,Bool.not_true,Bool.false_eq_true,↓reduceIte] at result
      exact ⟨b,field,address,value,accessed,evaluated,typed,(Transition.next.inj (Except.ok.inj result)).symm⟩

theorem check_access (p : Program) (c next : Config) (name : Name) (index : Expr) (fields : List Name) (write : Bool) (check : Check)
    (performed : performStmt p c (.checkAccess name index fields write check) = .ok (.next next)) : next = c := by
  simp only [performStmt] at performed
  by_cases empty : fields.isEmpty = true
  · simp only [empty,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind,Pure.pure,Except.pure] at performed; cases performed
  · simp only [empty,↓reduceIte,Bool.false_eq_true,Bind.bind,Except.bind,Pure.pure,Except.pure] at performed
    obtain ⟨addresses,computed,result⟩ := (bind_ok _ _ _).mp performed
    split at result
    · exact (Transition.next.inj (Except.ok.inj result)).symm
    · cases result

#print axioms load
#print axioms store
#print axioms check_access
end SClean.MemorySource
