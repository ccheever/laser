import Validator.Lower.FragmentV1.Simulation.Expressions.Context

/-!
[inferred] Factor the existing executable validation, following DAGValidation's
proved for-loop extraction, to recover buffer/pool name disjointness.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — implicit pools and descriptor parameters have distinct names.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1
open Showcase.FragmentV1.Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false

private def prefixCheck (p : Program) : EvalM Unit := do
  if !distinct (p.functions.map (·.name)) || !distinct (p.layouts.map (·.name)) ||
      !distinct (p.constants.map (·.name)) then throw "duplicate program declaration"
  for l in p.layouts do if !l.valid then throw "invalid layout"
  for pool in p.constants do
    if pool.alignment = 0 then throw "invalid constant alignment"
    discard (p.layout "u8")
  discard (p.function p.entry.function)

private def functionPrefix (p : Program) (fn : Function) : EvalM Unit := do
  let f ← staticFrame p fn
  if !distinct (f.buffers.map (·.name)) then throw "duplicate buffer/pool binding"
  if (f.bindings.map (·.decl.name)).any (fun n => f.buffers.any (·.name == n)) then
    throw "scalar/buffer name collision"
  let names := fn.params.flatMap fun param => match param with
    | .value n => [n] | .inout ns => ns | .buffer _ => []
  if !distinct names then throw "duplicate parameter"
  for param in fn.params do
    match param with
    | .value n => discard (f.binding n)
    | .inout ns => discard (rootBindings f ns)
    | .buffer b => discard (p.layout b.layout)
  checkStmt p f 0 fn.body

private def checkedFunction (p : Program) (fn : Function) : EvalM Unit := do
  functionPrefix p fn
  checkDAG p (p.functions.length+1) [] fn.name

private def allFunctions (p : Program) : EvalM Unit := do
  for fn in p.functions do checkedFunction p fn

private theorem bind_ite (condition : Prop) [Decidable condition]
    (yes no : Except ε α) (next_ : α → Except ε β) :
    (if condition then yes else no) >>= next_ =
      if condition then yes >>= next_ else no >>= next_ := by split <;> rfl

private theorem validate_factor (p : Program) :
    p.validate = (do prefixCheck p; allFunctions p) := by
  simp only [Program.validate, prefixCheck, allFunctions, checkedFunction, functionPrefix,
    bind_assoc, bind_ite]
  rfl

private theorem suffix_ok (first : Except ε α) (last : Except ε β) (value : β)
    (h : (do let _ ← first; last) = .ok value) : last = .ok value := by
  cases first <;> simp_all [bind, Except.bind]

private theorem prefix_ok (first last : Except ε Unit)
    (h : (do first; last) = .ok ()) : first = .ok () := by
  cases first with
  | error e => cases h
  | ok u => cases u; rfl

private theorem for_member (f : α → Except ε Unit) (xs : List α)
    (h : (do for x in xs do f x : Except ε Unit) = .ok ()) : ∀ x ∈ xs, f x = .ok () := by
  induction xs with
  | nil => simp
  | cons head tail ih =>
    cases hh : f head with
    | error e => simp [hh, bind, Except.bind, pure, Except.pure] at h
    | ok u =>
      cases u
      have ht : (do for x in tail do f x : Except ε Unit) = .ok () := by
        simpa [hh, bind, Except.bind, pure, Except.pure] using h
      intro x hx
      rcases List.mem_cons.mp hx with rfl | hx
      · exact hh
      · exact ih ht x hx

theorem validated_buffer_names (p : Program) (fn : Function) (frame : Frame)
    (h : p.validate = .ok ()) (hm : fn ∈ p.functions) (hf : staticFrame p fn = .ok frame) :
    (frame.buffers.map (·.name)).Nodup := by
  rw [validate_factor] at h
  have hall := suffix_ok (prefixCheck p) (allFunctions p) () h
  have hfn := for_member (checkedFunction p) p.functions hall fn hm
  have hp := prefix_ok (functionPrefix p fn) _ hfn
  apply nodup_of_distinct
  cases hd : distinct (frame.buffers.map (·.name)) with
  | true => rfl
  | false =>
    unfold functionPrefix at hp
    simp only [hf, bind, Except.bind, hd, Bool.not_false, ite_true] at hp
    contradiction

theorem static_buffer_names (p : Program) (fn : Function) (frame : Frame)
    (h : staticFrame p fn = .ok frame) :
    frame.buffers.map (·.name) =
      fn.params.filterMap (fun param => match param with | .buffer spec => some spec.name | _ => none) ++
      p.constants.map (·.name) := by
  let initial : State := {mem := fun _ => 0, initialized := fun _ => false}
  let buffers := fn.params.filterMap (fun param => match param with
    | .buffer b => some (Buffer.mk b.name b.name .tokens 0 0 b.layout b.writable)
    | _ => none)
  let pools := p.constants.map (fun c => Buffer.mk c.name c.name .constant 0 c.bytes.length "u8" false)
  change (do let pair ← allocateFrame fn initial; pure {pair.1 with buffers := buffers ++ pools}) = .ok frame at h
  cases ha : allocateFrame fn initial with
  | error e => rw [ha] at h; cases h
  | ok pair =>
    rcases pair with ⟨f,state⟩
    rw [ha] at h
    have same : {f with buffers := buffers ++ pools} = frame := Except.ok.inj h
    subst frame
    simp only [buffers, pools, List.map_append, List.map_map, List.map_filterMap]
    congr 1
    apply congrArg (fun f => fn.params.filterMap f)
    funext param
    cases param <;> rfl

#print axioms validated_buffer_names
#print axioms static_buffer_names
end Validator.Lower.FragmentV1.Simulation.Expressions
