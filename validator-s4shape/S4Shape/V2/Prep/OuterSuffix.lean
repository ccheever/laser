import S4Shape.V2.Prep.Activation

-- @ref LLP 0002.003#118-s4-the-route — extend only the outermost continuation while preserving every nested activation and scalar state.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def outerCallers (suffix : List Task) : List Caller → List Caller
  | [] => []
  | [saved] => [{saved with rest := saved.rest ++ suffix}]
  | saved :: next :: older => saved :: outerCallers suffix (next :: older)

def outerSuffix (suffix : List Task) (c : Config) : Config :=
  { c with
    todo := if c.callers.isEmpty then c.todo ++ suffix else c.todo
    callers := outerCallers suffix c.callers }

@[simp] theorem outerCallers_frames : (outerCallers suffix callers).map Caller.frame = callers.map Caller.frame := by
  induction callers with
  | nil => rfl
  | cons saved older ih => cases older <;> simp_all [outerCallers]

@[simp] theorem outerCallers_any (test : Frame → Bool) :
    (outerCallers suffix callers).any (fun saved => test saved.frame) = callers.any (fun saved => test saved.frame) := by
  induction callers with
  | nil => rfl
  | cons saved older ih => cases older <;> simp_all [outerCallers]

@[simp] theorem outerCallers_function_any (name : Name) :
    (outerCallers suffix callers).any (·.frame.function == name) = callers.any (·.frame.function == name) := by
  induction callers with
  | nil => rfl
  | cons saved older ih => cases older <;> simp_all [outerCallers]

@[simp] theorem outerCallers_cons (saved : Caller) :
    outerCallers suffix (saved :: older) =
      {saved with rest := if older.isEmpty then saved.rest ++ suffix else saved.rest} :: outerCallers suffix older := by
  cases older <;> rfl

@[simp] theorem outerSuffix_cons {c : Config} (task : Task) :
    outerSuffix suffix {c with todo := task :: rest} =
      {outerSuffix suffix {c with todo := rest} with todo := task :: (outerSuffix suffix {c with todo := rest}).todo} := by
  cases h : c.callers <;> simp [outerSuffix,h]

 theorem prepareCall_outerSuffix
    (prepared : prepareCall p c dst name args = .ok d) :
    prepareCall p (outerSuffix suffix c) dst name args = .ok (outerSuffix suffix d) := by
  unfold prepareCall at prepared ⊢
  simp only [outerSuffix,outerCallers_function_any]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at prepared ⊢
  split at prepared
  · simp_all [Bind.bind,Except.bind]
  · rename_i noRecursion
    try simp only [noRecursion,ite_false]
    repeat' (split at prepared <;> (try simp_all [List.all_eq_true,List.any_eq_true,outerSuffix,outerCallers_cons,Bind.bind,Except.bind,Pure.pure,Except.pure]))

    all_goals cases prepared
    all_goals simp_all [outerSuffix,outerCallers_cons,List.all_eq_true,List.any_eq_true]
    all_goals repeat' (split <;> (try simp_all [List.all_eq_true,List.any_eq_true]))
    all_goals grind

 theorem returnValues_outerSuffix
    (returned : returnValues c values = .ok (.next d)) :
    returnValues (outerSuffix suffix c) values = .ok (.next (outerSuffix suffix d)) := by
  unfold returnValues at returned ⊢
  simp only [outerSuffix]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at returned ⊢
  split at returned
  · contradiction
  · rename_i accepted
    simp only [accepted,ite_false]
    cases callers : c.callers with
    | nil => simp only [callers] at returned; cases returned
    | cons saved older =>
      simp only [callers] at returned
      simp only [callers,outerCallers_cons]
      cases assigned : assignValues saved.frame c.state saved.destinations values with
      | error message => simp only [assigned] at returned; cases returned
      | ok state =>
        simp only [assigned,Except.ok.injEq,Transition.next.injEq] at returned
        subst d
        simp only [assigned]
        simp [outerSuffix,outerCallers_cons]

end S4Shape.Callee
