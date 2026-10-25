import Validator.Lower.FragmentV1.CertificateStatements
import Validator.Lower.FragmentV1.SyntaxEq
import Std.Data.TreeMap.Raw.Basic

/-!
[inferred] Finite syntactic lowering certificate. Recipe labels resolve against
the image's pools; ImagePlacement separately checks bytes, decoding and bounds.
No execution-refinement or termination premise occurs in this certificate.
-- @ref LLP 0002.003#34-producers — independent syntax check on the emitted image.
-/
namespace Validator.Lower.FragmentV1.Certificate
open Showcase.FragmentV1 Lower.FragmentV1

abbrev Labels := Std.TreeMap.Raw String Nat Ord.compare

def labelOffset (labels : Labels) (name : Label) : LowerM Nat :=
  requireSome (labels.get? name) ("missing label: " ++ name)

def gatherLabels : List Item → Nat → Labels → LowerM (Labels × Nat)
  | [], pc, labels => .ok (labels, pc)
  | .label name :: rest, pc, labels =>
    if labels.contains name then .error (.layout ("duplicate label: " ++ name))
    else gatherLabels rest pc (labels.insert name pc)
  | _ :: rest, pc, labels =>
    if pc+4 ≤ 2^32 then gatherLabels rest (pc+4) labels
    else .error (.layout "code exceeds 32-bit image extent")

def withPools (labels : Labels) (pools : List FragmentV1Machine.PoolOffset) : LowerM Labels := do
  let mut all := labels
  for pool in pools do
    if all.contains pool.name then throw (.layout ("duplicate pool label: " ++ pool.name))
    all := all.insert pool.name pool.offset
  return all

def relativeLabel (labels : Labels) (pc : Nat) (target : Label) : LowerM Addr := do
  let offset ← labelOffset labels target
  return BitVec.ofInt 64 (Int.ofNat offset - Int.ofNat pc)

def resolveItem (code all : Labels) (pc : Nat) : Item → LowerM (Option Arm64.Instr)
  | .label _ => .ok none
  | .instruction instruction => .ok (some instruction)
  | .branch link target => do return some (.branch link (← relativeLabel code pc target))
  | .branchCond cond target => do return some (.branchCond cond (← relativeLabel code pc target))
  | .compareBranch width nonzero reg target => do
    return some (.compareBranch width nonzero reg (← relativeLabel code pc target))
  | .adr reg target => do return some (.adr false reg (← relativeLabel all pc target))

def resolveItems (code all : Labels) : List Item → Nat → LowerM (List Arm64.Instr)
  | [], _ => .ok []
  | item :: rest, pc => do
    match ← resolveItem code all pc item with
    | none => resolveItems code all rest pc
    | some instruction => return instruction :: (← resolveItems code all rest (pc+4))

/-- Per-expression recipe, including its fresh-label output. -/
def expressionRecipe (ctx : Context) (depth : Nat) (expr : Expr) (fresh : Nat) :
    LowerM (List Item × Nat) := do
  let (_, state) ← (expression ctx depth expr).run { fresh }
  return (state.items.reverse, state.fresh)

/-- Per-statement syntax includes nested nodes and call-continuation metadata. -/
def statementRecipe (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) (fresh : Nat) : LowerM BuildState := do
  let (_, state) ← (statement ctx path exits continuation stmt).run { fresh }
  return { state with
    items := state.items.reverse
    nodes := state.nodes.reverse
    calls := state.calls.reverse }

structure Resolved where
  instructions : List Arm64.Instr
  nodes : List NodeBoundary
  calls : List CallBoundary
  deriving Repr, DecidableEq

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

def resolve (pools : List FragmentV1Machine.PoolOffset) (symbolic : BuildState) : LowerM Resolved := do
  let (labels, _) ← gatherLabels symbolic.items 0 {}
  let all ← withPools labels pools
  let instructions ← resolveItems labels all symbolic.items 0
  let nodes ← symbolic.nodes.mapM (resolveNode labels)
  let calls ← symbolic.calls.mapM (resolveCall labels)
  return ⟨instructions, nodes, calls⟩

/-- Every function is checked, with the entry function first. -/
def expected (p : Program) (candidate : AllocationCandidate)
    (pools : List FragmentV1Machine.PoolOffset) : LowerM Resolved := do
  resolve pools (← lowerProgram p candidate)

/-- Fieldwise presentation avoids duplicate global DecidableEq instances for
B's allocation structures. -/
def AllocationSame (a b : AllocationCandidate) : Prop :=
  a.hostSaveOffsets = b.hostSaveOffsets ∧
  a.frames.map (fun f => (f.function, f.offset, f.bytes,
    f.homes.map (fun h => (h.name, h.ty, h.offset, h.indirect, h.register)),
    f.descriptors.map (fun d => (d.name, d.baseOffset, d.lengthOffset)),
    f.results, f.temporaries, f.savedLink)) =
  b.frames.map (fun f => (f.function, f.offset, f.bytes,
    f.homes.map (fun h => (h.name, h.ty, h.offset, h.indirect, h.register)),
    f.descriptors.map (fun d => (d.name, d.baseOffset, d.lengthOffset)),
    f.results, f.temporaries, f.savedLink))

set_option synthInstance.maxSize 4096 in
instance (a b : AllocationCandidate) : Decidable (AllocationSame a b) := by
  unfold AllocationSame
  infer_instance

/-- A nested while's preparation runs in its surrounding loop scope in the
IR. B2 currently gives preparation the inner exits; reject preparations that
can transfer to an enclosing loop until that lowering case is repaired. -/
def escapesLoop : Stmt → Bool
  | .breakLoop | .continueLoop => true
  | .seq first second => escapesLoop first || escapesLoop second
  | .ite prep _ yes no => escapesLoop prep || escapesLoop yes || escapesLoop no
  | .while prep _ _ _ => escapesLoop prep
  | _ => false

def loopPreparationsSupported : Stmt → Bool
  | .seq first second => loopPreparationsSupported first && loopPreparationsSupported second
  | .ite prep _ yes no =>
    loopPreparationsSupported prep && loopPreparationsSupported yes && loopPreparationsSupported no
  | .while prep _ _ body =>
    !escapesLoop prep && loopPreparationsSupported prep && loopPreparationsSupported body
  | _ => true

def LoweringCertificate (p : Program) (candidate : AllocationCandidate) (image : Image) : Prop :=
  AllocationSame image.allocation candidate ∧ image.entryOffset = 0 ∧ EntryShape p ∧
  p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false ∧
  p.functions.all (fun fn => loopPreparationsSupported fn.body) = true ∧
  match expected p candidate image.poolOffsets with
  | .error _ => False
  | .ok spec => image.intentions = spec.instructions ∧
      image.nodes = spec.nodes ∧ image.calls = spec.calls

instance (p : Program) (candidate : AllocationCandidate) (image : Image) :
    Decidable (LoweringCertificate p candidate image) := by
  unfold LoweringCertificate
  cases expected p candidate image.poolOffsets <;> infer_instance

def check (p : Program) (candidate : AllocationCandidate) (image : Image) : Bool :=
  decide (LoweringCertificate p candidate image)

theorem check_sound (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : check p candidate image = true) : LoweringCertificate p candidate image :=
  of_decide_eq_true h

theorem check_iff (p : Program) (candidate : AllocationCandidate) (image : Image) :
    check p candidate image = true ↔ LoweringCertificate p candidate image := by
  exact decide_eq_true_iff

theorem layout (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : LoweringCertificate p candidate image) :
    ∃ spec, expected p candidate image.poolOffsets = .ok spec ∧
      image.entryOffset = 0 ∧ image.intentions = spec.instructions ∧
      image.nodes = spec.nodes ∧ image.calls = spec.calls := by
  obtain ⟨_, he, _, _, _, hs⟩ := h
  cases hx : expected p candidate image.poolOffsets with
  | error e => simp [hx] at hs
  | ok spec => exact ⟨spec, rfl, he, by simpa [hx] using hs⟩

/-- B can split kernel evaluation at function-data and label-resolution
boundaries instead of reducing the entire lexer check in one kernel task. -/
theorem of_resolved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (symbolic : BuildState) (spec : Resolved)
    (ha : AllocationSame image.allocation candidate) (he : image.entryOffset = 0)
    (hshape : EntryShape p)
    (hnolanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false)
    (hpreps : p.functions.all (fun fn => loopPreparationsSupported fn.body) = true)
    (hsource : lowerProgram p candidate = .ok symbolic)
    (hresolve : resolve image.poolOffsets symbolic = .ok spec)
    (hi : image.intentions = spec.instructions) (hn : image.nodes = spec.nodes) (hc : image.calls = spec.calls) :
    LoweringCertificate p candidate image := by
  refine ⟨ha, he, hshape, hnolanes, hpreps, ?_⟩
  have hx : expected p candidate image.poolOffsets = .ok spec := by
    unfold expected
    rw [hsource]
    exact hresolve
  simpa only [hx] using And.intro hi (And.intro hn hc)

#print axioms of_resolved
#print axioms check_sound
#print axioms layout
end Validator.Lower.FragmentV1.Certificate
