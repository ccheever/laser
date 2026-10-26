import S4Shape.Callee.TailExtension

-- @ref LLP 0002.003#118-s4-the-route — remove the root's artificial local continuation without changing its actual execution.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

def extendTransition (tail : List Task) : Transition → Transition
  | .next c => .next (extendOuter tail c)
  | .halt outcome c => .halt outcome (extendOuter tail c)

theorem except_map_bind (action : Except ε α) (next : α → Except ε β) (map : β → γ) :
    (action >>= next).map map = action >>= fun x => (next x).map map := by
  cases action <;> rfl

theorem except_bind_map (action : Except ε α) (map : α → β) (next : β → Except ε γ) :
    action.map map >>= next = action >>= fun x => next (map x) := by
  cases action <;> rfl

theorem except_map_pure (value : α) (map : α → β) :
    (pure value : Except ε α).map map = pure (map value) := rfl

theorem except_map_error (error : ε) (map : α → β) :
    (throw error : Except ε α).map map = throw error := rfl

theorem except_map_ite (condition : Prop) [Decidable condition]
    (yes no : Except ε α) (map : α → β) :
    (if condition then yes else no).map map =
      if condition then yes.map map else no.map map := by
  split <;> rfl

theorem except_map_option (value : Option δ) (none : Except ε α) (some : δ → Except ε α)
    (map : α → β) :
    (match value with | .none => none | .some x => some x).map map =
      match value with | .none => none.map map | .some x => (some x).map map := by
  cases value <;> rfl

theorem except_bind_congr (action : Except ε α) (left right : α → Except ε β)
    (equal : ∀ value, left value = right value) :
    (action >>= left) = (action >>= right) := congrArg (fun next => action >>= next) (funext equal)

theorem prepareCall_extendOuter_total :
    prepareCall p (extendOuter tail c) dst name args =
      (prepareCall p c dst name args).map (extendOuter tail) := by
  unfold prepareCall
  simp only [extendOuter]
  rw [extendOuterCallers_any (tail := tail) (callers := c.callers) (fun f => f.function == name)]
  cases recursive : (c.frame.function == name || c.callers.any (fun caller => caller.frame.function == name)) with
  | true => simp only [recursive,ite_true] <;> rfl
  | false =>
    simp only [recursive,Bool.false_eq_true,ite_false]
    cases lookup : p.function name with
    | error message => simp only [lookup,Bind.bind,Except.bind,Except.map] <;> rfl
    | ok fn =>
      simp only [lookup,Bind.bind,Except.bind]
      cases destinations : (dst.length != fn.results.length || !distinct dst) with
      | true => simp only [destinations,ite_true,Except.map] <;> rfl
      | false =>
        simp only [destinations,Bool.false_eq_true,ite_false]
        cases targets : dst.mapM c.frame.binding with
        | error message => simp only [targets,Bind.bind,Except.bind,Except.map] <;> rfl
        | ok bindings =>
          simp only [targets,Bind.bind,Except.bind]
          cases types : (!(bindings.zip fn.results).all (fun (b,ty) => b.decl.ty == ty)) with
          | true => simp only [types,ite_true,Except.map] <;> rfl
          | false =>
            simp only [types,Bool.false_eq_true,ite_false]
            cases allocation : allocateFrame fn c.state with
            | error message => simp only [allocation,Bind.bind,Except.bind,Except.map] <;> rfl
            | ok pair =>
              obtain ⟨frame,state⟩ := pair
              simp only [allocation,Bind.bind,Except.bind]
              cases arguments : prepareArgs c.frame {callee := frame,state := state} fn.params args with
              | error message => simp only [arguments,Bind.bind,Except.bind,Except.map] <;> rfl
              | ok prepared =>
                simp only [arguments,Bind.bind,Except.bind]
                cases collision : ((c.frame.buffers.filter (fun b => b.role == .constant)).any
                    (fun b => prepared.callee.buffers.any (fun other => other.name == b.name))) with
                | true => simp only [collision,ite_true,Except.map] <;> rfl
                | false =>
                  simp only [collision,Bool.false_eq_true,ite_false,Pure.pure,Except.pure,Except.map]
                  cases callers : c.callers <;>
                    simp only [extendOuter,extendOuterCallers,callers,List.isEmpty_nil,List.isEmpty_cons,
                      Bool.false_eq_true,ite_false,ite_true]

theorem returnValues_extendOuter_total :
    returnValues (extendOuter tail c) values =
      (returnValues c values).map (extendTransition tail) := by
  unfold returnValues
  simp only [extendOuter]
  cases bad : (values.length != c.frame.results.length ||
      !(c.frame.results.zip values).all (fun (ty,v) => ty.accepts v)) with
  | true => simp only [bad,ite_true,Bind.bind,Except.bind,Except.map] <;> rfl
  | false =>
    simp only [bad,Bool.false_eq_true,ite_false,Bind.bind,Except.bind]
    cases callers : c.callers with
    | nil =>
      simp only [callers,extendOuterCallers,Pure.pure,Except.pure,Except.map,extendTransition,
        extendOuter,List.isEmpty_nil,ite_true]
    | cons caller older =>
      simp only [callers,extendOuterCallers]
      cases assigned : assignValues caller.frame c.state caller.destinations values with
      | error message => simp only [assigned,Bind.bind,Except.bind,Except.map] <;> rfl
      | ok state =>
        simp only [assigned,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map]
        cases older <;> rfl

end S4Shape.Callee.LiteWire
