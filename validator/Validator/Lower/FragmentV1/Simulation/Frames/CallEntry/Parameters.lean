import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ArgumentWindows
import Validator.Lower.FragmentV1.Simulation.Frames.Ownership

/-!
[inferred] Scalar formal names are unique in a validated function, including
names nested in inout bundles. A value formal therefore has a direct home.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — match argument modes to checked canonical homes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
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

def parameterNames : Param → List Name
  | .value name => [name]
  | .inout names => names
  | .buffer _ => []

theorem validated_parameter_names (p : Program) (fn : Function)
    (valid : p.validate = .ok ()) (member : fn ∈ p.functions) :
    (fn.params.flatMap parameterNames).Nodup := by
  rw [validate_factor] at valid
  have hall := suffix_ok (prefixCheck p) (allFunctions p) () valid
  have hfn := for_member (checkedFunction p) p.functions hall fn member
  have hp := prefix_ok (functionPrefix p fn) _ hfn
  apply nodup_of_distinct
  cases hd : distinct (fn.params.flatMap parameterNames) with
  | true => rfl
  | false =>
    unfold functionPrefix at hp
    cases frameRun : staticFrame p fn with
    | error message => simp [frameRun, bind, Except.bind] at hp
    | ok frame =>
      simp only [frameRun, bind, Except.bind] at hp
      split at hp
      · cases hp
      · split at hp
        · cases hp
        · have duplicate : distinct (fn.params.flatMap fun param => match param with
              | .value name => [name] | .inout names => names | .buffer _ => []) = false := hd
          simp only [duplicate, Bool.not_false, ite_true] at hp
          cases hp

theorem value_not_inout (fn : Function) (name : Name)
    (unique : (fn.params.flatMap parameterNames).Nodup)
    (value : Param.value name ∈ fn.params) : inoutFormal fn name = false := by
  apply Bool.eq_false_iff.mpr
  intro present
  obtain ⟨param, member, borrowed⟩ := List.any_eq_true.mp present
  cases param with
  | value other => cases borrowed
  | buffer spec => cases borrowed
  | inout names =>
    have inNames : name ∈ names := by simpa using borrowed
    have distinct : Param.value name ≠ Param.inout names := by intro h; cases h
    exact nodup_flatMap_separate fn.params parameterNames unique (.value name) (.inout names)
      value member distinct name name (by simp [parameterNames]) inNames rfl

theorem value_home_direct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = fn.name)
    (name : Name) (value : Param.value name ∈ fn.params) (home : Home)
    (found : Certificate.home layout name = .ok home) : home.indirect = false := by
  have fnMember := (lookup_function lookup).1
  have hm := home_lookup layout name home found
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember function.symm
  have indirect := (checked.2.2.1 home hm.1).1
  rw [hm.2] at indirect
  exact indirect.trans (value_not_inout fn name (validated_parameter_names p fn static.valid fnMember) value)

#print axioms validated_parameter_names
#print axioms value_home_direct
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
