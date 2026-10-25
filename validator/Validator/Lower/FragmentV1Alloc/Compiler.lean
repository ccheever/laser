import Validator.Lower.FragmentV1Alloc.Statements
import Validator.Lower.FragmentV1Alloc.Labels

/-!+[inferred] The concrete compiler uses lane B1's checked encoder and layout.
Allocation checking precedes lowering; the emitted image is checked separately.
-- @ref LLP 0002.003#34-producers — executable checked compilation, without planner trust.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def resolveNode (labels : Labels) (node : SymbolicNode) : LowerM NodeBoundary := do
  let start ← labelOffset labels node.startLabel
  let finish ← labelOffset labels node.endLabel
  let returned ← labelOffset labels node.returnLabel
  let broken ← labelOffset labels node.breakLabel
  let continued ← labelOffset labels node.continueLabel
  if finish < start || (finish-start) % 4 != 0 then throw (.layout "invalid node extent")
  return ⟨node.function, node.path, node.source,
    ⟨start, (finish-start)/4, returned, broken, continued⟩⟩

def resolveCall (labels : Labels) (site : SymbolicCall) : LowerM CallBoundary := do
  return ⟨site.caller, site.callee, site.path, ← labelOffset labels site.returnLabel, site.continuation⟩

structure Resolved where
  instructions : List Arm64.Instr
  nodes : List NodeBoundary
  calls : List CallBoundary

def resolveSymbolic (p : Program) (symbolic : BuildState) : LowerM Resolved := do
  let items := symbolic.items
  let (labels, codeBytes) ← gatherLabels items 0 {}
  let pools ← Encode.placePools p.constants codeBytes
  let all ← withPools labels pools.offsets
  let instructions ← resolveItems labels all items 0
  let nodes ← symbolic.nodes.mapM (resolveNode labels)
  let calls ← symbolic.calls.mapM (resolveCall labels)
  return ⟨instructions, nodes, calls⟩

def layoutResolved (p : Program) (candidate : AllocationCandidate) (resolved : Resolved) : LowerM Image :=
  let entry := functionLabel p.entry.function
  let concrete := Encode.Item.label entry :: resolved.instructions.map Encode.Item.instruction
  Encode.layoutRaw ⟨p, candidate, concrete, entry, resolved.nodes, resolved.calls⟩

def layoutSymbolic (p : Program) (candidate : AllocationCandidate) (symbolic : BuildState) : LowerM Image := do
  layoutResolved p candidate (← resolveSymbolic p symbolic)

theorem layoutSymbolic_resolved (p : Program) (candidate : AllocationCandidate)
    (symbolic : BuildState) (resolved : Resolved) (h : resolveSymbolic p symbolic = .ok resolved) :
    layoutSymbolic p candidate symbolic = layoutResolved p candidate resolved := by
  unfold layoutSymbolic
  rw [h]
  rfl

def emitImageRaw (p : Program) (candidate : AllocationCandidate) : LowerM Image := do
  if !(decide (EntryShape p)) then throw (.unsupported "entry ABI shape")
  if p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) then
    throw (.unsupported "lane128 local")
  layoutSymbolic p candidate (← lowerProgram p candidate)

theorem emitImageRaw_lowered (p : Program) (candidate : AllocationCandidate) (symbolic : BuildState)
    (he : EntryShape p)
    (hl : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false)
    (hs : lowerProgram p candidate = .ok symbolic) :
    emitImageRaw p candidate = layoutSymbolic p candidate symbolic := by
  have hd : decide (EntryShape p) = true := decide_eq_true he
  unfold emitImageRaw
  rw [hd]
  simp only [Bool.not_true, Bool.false_eq_true, ite_false]
  rw [hl]
  simp only [Bool.false_eq_true, ite_false]
  rw [hs]
  rfl

def emitImage (p : Program) (candidate : AllocationCandidate) : LowerM Image := do
  Encode.checkedImage p (← emitImageRaw p candidate)

def compiler : Compiler := Encode.compiler check (fun p => .ok (plan p)) emitImage

theorem compiler_compile (p : Program) : compiler.compile p =
    Encode.compileWith check emitImage p (plan p) := rfl

theorem compileWith_checked (p : Program) (candidate : AllocationCandidate)
    (hv : p.validate = .ok ()) (hc : check p candidate = .ok ()) :
    Encode.compileWith check emitImage p candidate = (do
      let image ← emitImage p candidate
      Encode.checkedImage p { image with allocation := candidate }) := by
  unfold Encode.compileWith
  rw [hv]
  simp only [hc, bind, Except.bind]

theorem checkerSound : CheckerSound compiler := check_sound

theorem encodeRoundTrip : EncodeRoundTrip compiler :=
  Encode.EncodeRoundTrip compiler rfl

theorem placementSound : PlacementSound compiler :=
  Encode.PlacementSound check (fun p => .ok (plan p)) emitImage

#print axioms checkerSound
#print axioms encodeRoundTrip
#print axioms placementSound

end Validator.Lower.FragmentV1Alloc
