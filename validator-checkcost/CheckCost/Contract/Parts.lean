import Program
import Validator.Showcase.FragmentV1Relation

-- @ref LLP 0010.002#2-choices — split evaluation, preserve validate and its statement.
namespace CheckCost.Contract
open Validator.Showcase.FragmentV1

instance [DecidableEq ε] [DecidableEq α] : DecidableEq (Except ε α)
  | .ok a, .ok b => if h : a = b then isTrue (congrArg Except.ok h)
    else isFalse (fun e => h (Except.ok.inj e))
  | .error a, .error b => if h : a = b then isTrue (congrArg Except.error h)
    else isFalse (fun e => h (Except.error.inj e))
  | .ok _, .error _ => isFalse (fun e => nomatch e)
  | .error _, .ok _ => isFalse (fun e => nomatch e)


def header (p : Program) : EvalM Unit := do
  if !distinct (p.functions.map (·.name)) || !distinct (p.layouts.map (·.name)) ||
      !distinct (p.constants.map (·.name)) then throw "duplicate program declaration"
  for l in p.layouts do if !l.valid then throw "invalid layout"
  for pool in p.constants do
    if pool.alignment = 0 then throw "invalid constant alignment"
    discard (p.layout "u8")
  discard (p.function p.entry.function)

def preflight (p : Program) (fn : Function) (f : Frame) : EvalM Unit := do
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

def framePart (p : Program) (fn : Function) : EvalM Unit := do
  let f ← staticFrame p fn
  preflight p fn f

def stmtPart (p : Program) (fn : Function) : EvalM Unit := do
  let f ← staticFrame p fn
  checkStmt p f 0 fn.body

def dagPart (p : Program) (fn : Function) : EvalM Unit :=
  checkDAG p (p.functions.length + 1) [] fn.name

end CheckCost.Contract
