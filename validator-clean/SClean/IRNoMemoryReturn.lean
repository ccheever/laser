import SClean.IRNext

/-!
[inferred] A memory statement can advance, fail a check, or diagnose an error;
it cannot produce a returned result. Thus an observed terminal return belongs
to the already proved pure control transport.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close terminal coverage without assuming successful guards at failed endpoints.
-/
namespace SClean.IRNoMemoryReturn
open Validator Showcase.FragmentV1 Lower.FragmentV1
open Simulation.Statements (bind_ok)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem statement (p : Program) (c final : Config) (statement : Stmt) (values : List Value)
    (memory : PureStatements.supported statement = false) :
    performStmt p c statement ≠ .ok (.halt (.returned values) final) := by
  intro returned
  cases statement with
  | load destination name index fieldName check =>
    simp only [performStmt] at returned
    obtain ⟨⟨b,field,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp returned
    cases ok with
    | false =>
      simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest
      cases check <;> cases rest
    | true =>
      simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
      obtain ⟨written,write,result⟩ := (bind_ok _ _ _).mp rest
      cases result
  | loadLane destination name offset check =>
    simp only [performStmt] at returned
    obtain ⟨⟨b,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp returned
    cases ok with
    | false =>
      simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest
      cases check <;> cases rest
    | true =>
      simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
      obtain ⟨written,write,result⟩ := (bind_ok _ _ _).mp rest
      cases result
  | store name index fieldName expr check =>
    simp only [performStmt] at returned
    obtain ⟨⟨b,field,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp returned
    cases ok with
    | false =>
      simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest
      cases check <;> cases rest
    | true =>
      simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
      obtain ⟨value,evaluated,result⟩ := (bind_ok _ _ _).mp rest
      cases typed : field.ty.accepts value with
      | false => simp only [typed,Bool.not_false,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind] at result; cases result
      | true => simp only [typed,Bool.not_true,Bool.false_eq_true,↓reduceIte] at result; cases result
  | storeLane name offset expr check =>
    simp only [performStmt] at returned
    obtain ⟨⟨b,address,ok⟩,accessed,rest⟩ := (bind_ok _ _ _).mp returned
    cases ok with
    | false =>
      simp only [Bool.not_false,↓reduceIte,Pure.pure,Except.pure] at rest
      cases check <;> cases rest
    | true =>
      simp only [Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
      obtain ⟨value,evaluated,result⟩ := (bind_ok _ _ _).mp rest
      cases typed : Ty.lane128.accepts value with
      | false => simp only [typed,Bool.not_false,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind] at result; cases result
      | true => simp only [typed,Bool.not_true,Bool.false_eq_true,↓reduceIte] at result; cases result
  | checkAccess name index fields write check =>
    simp only [performStmt] at returned
    by_cases empty : fields.isEmpty = true
    · simp only [empty,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind,Pure.pure,Except.pure] at returned
      cases returned
    · simp only [empty,↓reduceIte,Bool.false_eq_true,Bind.bind,Except.bind,Pure.pure,Except.pure] at returned
      obtain ⟨addresses,computed,result⟩ := (bind_ok _ _ _).mp returned
      split at result
      · cases result
      · cases check <;> cases result
  | _ => cases memory

#print axioms statement
end SClean.IRNoMemoryReturn
