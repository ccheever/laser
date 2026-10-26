import S4Shape.Callee.SourceHead

-- @ref LLP 0002.003#118-s4-the-route — extend only the outermost invocation's continuation while retaining nested callee tasks.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

def extendOuterCallers (tail : List Task) : List Caller → List Caller
  | [] => []
  | caller :: older =>
    {caller with rest := if older.isEmpty then caller.rest ++ tail else caller.rest} ::
      extendOuterCallers tail older

def extendOuter (tail : List Task) (c : Config) : Config :=
  {c with
    todo := if c.callers.isEmpty then c.todo ++ tail else c.todo
    callers := extendOuterCallers tail c.callers}

@[simp] theorem extendOuter_state : (extendOuter tail c).state = c.state := rfl
@[simp] theorem extendOuter_frame : (extendOuter tail c).frame = c.frame := rfl

@[simp] theorem extendOuterCallers_any (test : Frame → Bool) :
    (extendOuterCallers tail callers).any (fun c => test c.frame) = callers.any (fun c => test c.frame) := by
  induction callers with
  | nil => rfl
  | cons caller older ih => simp only [extendOuterCallers,List.any_cons,ih]

theorem prepareCall_extendOuter (prepared : prepareCall p c dst name args = .ok d) :
    prepareCall p (extendOuter tail c) dst name args = .ok (extendOuter tail d) := by
  unfold prepareCall at prepared ⊢
  simp only [extendOuter]
  rw [extendOuterCallers_any (tail := tail) (callers := c.callers) (fun f => f.function == name)]
  cases recursive : (c.frame.function == name || c.callers.any (fun caller => caller.frame.function == name)) with
  | true => simp only [recursive,ite_true] at prepared; cases prepared
  | false =>
    simp only [recursive,Bool.false_eq_true,ite_false] at prepared ⊢
    obtain ⟨fn,lookup,prepared⟩ := Hoare.Symbolic.bind_ok.mp prepared
    rw [lookup]
    simp only [Bind.bind,Except.bind]
    cases destinations : (dst.length != fn.results.length || !distinct dst) with
    | true => simp only [destinations,ite_true] at prepared; cases prepared
    | false =>
      simp only [destinations,Bool.false_eq_true,ite_false] at prepared ⊢
      obtain ⟨targets,targetLookup,prepared⟩ := Hoare.Symbolic.bind_ok.mp prepared
      rw [targetLookup]
      simp only [Bind.bind,Except.bind]
      cases types : (!(targets.zip fn.results).all (fun (b,ty) => b.decl.ty == ty)) with
      | true => simp only [types,ite_true] at prepared; cases prepared
      | false =>
        simp only [types,Bool.false_eq_true,ite_false] at prepared ⊢
        obtain ⟨⟨frame,state⟩,allocated,prepared⟩ := Hoare.Symbolic.bind_ok.mp prepared
        rw [allocated]
        simp only [Bind.bind,Except.bind]
        obtain ⟨argsReady,arguments,prepared⟩ := Hoare.Symbolic.bind_ok.mp prepared
        rw [arguments]
        simp only [Bind.bind,Except.bind]
        cases collision : ((c.frame.buffers.filter (·.role == .constant)).any
            (fun b => argsReady.callee.buffers.any (·.name == b.name))) with
        | true => simp only [collision,ite_true] at prepared; cases prepared
        | false =>
          simp only [collision,Bool.false_eq_true,ite_false] at prepared ⊢
          cases prepared
          cases callers : c.callers <;>
            simp only [extendOuter,extendOuterCallers,callers,List.isEmpty_nil,List.isEmpty_cons,
              Bool.false_eq_true,ite_true,ite_false,Pure.pure,Except.pure]

theorem returnValues_extendOuter (returned : returnValues c values = .ok (.next d)) :
    returnValues (extendOuter tail c) values = .ok (.next (extendOuter tail d)) := by
  have actual := returned
  unfold returnValues at actual
  repeat' (first | split at actual | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at actual)
  all_goals try contradiction
  all_goals cases actual
  all_goals simp_all [returnValues,extendOuter,extendOuterCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms prepareCall_extendOuter
#print axioms returnValues_extendOuter
end S4Shape.Callee
