import SInline.Stage.ProgramData
import Validator.Lower.FragmentV1Alloc.Snapshots

-- @ref LLP 0002.003#34-producers — factor static validation into bounded function checks.
namespace SInline.Stage.Validation
open Validator Showcase.FragmentV1
def prefixCheck (p : Program) : EvalM Unit := do
  if !distinct (p.functions.map (·.name)) || !distinct (p.layouts.map (·.name)) ||
      !distinct (p.constants.map (·.name)) then throw "duplicate program declaration"
  for l in p.layouts do if !l.valid then throw "invalid layout"
  for pool in p.constants do
    if pool.alignment = 0 then throw "invalid constant alignment"
    discard (p.layout "u8")
  discard (p.function p.entry.function)

def functionPrefix (p : Program) (fn : Function) : EvalM Unit := do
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

def checkedFunction (p : Program) (fn : Function) : EvalM Unit := do
  functionPrefix p fn
  checkDAG p (p.functions.length+1) [] fn.name

def allFunctions (p : Program) : EvalM Unit := do
  for fn in p.functions do checkedFunction p fn

theorem bind_ite (condition : Prop) [Decidable condition]
    (yes no : Except ε α) (next_ : α → Except ε β) :
    (if condition then yes else no) >>= next_ =
      if condition then yes >>= next_ else no >>= next_ := by
  split <;> rfl

theorem validate_factor (p : Program) :
    p.validate = (do prefixCheck p; allFunctions p) := by
  simp only [Program.validate, prefixCheck, allFunctions, checkedFunction, functionPrefix,
    bind_assoc, bind_ite]
  rfl



theorem for_functions_ok {α : Type} (f : α → EvalM Unit) (xs : List α)
    (checks : ∀ fn ∈ xs, f fn = .ok ()) :
    (do for fn in xs do f fn : EvalM Unit) = .ok () := by
  induction xs with
  | nil => rfl
  | cons head tail ih =>
    have hh := checks head (by simp)
    have ht := ih (fun fn member => checks fn (by simp [member]))
    simp only [List.forIn_cons,hh,bind,Except.bind,pure,Except.pure]
    exact ht

end SInline.Stage.Validation
