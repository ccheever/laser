import Validator.Lower.FragmentV1.Certificate

/-!
[inferred] Bounded kernel-check assembly for the certificate. These equations allow
per-function lowering and bounded label/instruction/node chunks instead.
All premises are syntactic computation equalities, never execution refinement.
[observed] The session-3 concrete probe was stopped at 36.45 GB; source:
/private/tmp/sc-s3sim-lean-status (recorded in the session report).
-- @ref LLP 0002.003#34-producers — candidate data may be quoted, but every part is kernel checked.
-/
namespace Validator.Lower.FragmentV1.Certificate
open Showcase.FragmentV1 Lower.FragmentV1

theorem lowerProgram_from_root (p : Program) (candidate : AllocationCandidate) (root : Function)
    (h : p.function p.entry.function = .ok root) :
    lowerProgram p candidate = lowerFunctions p candidate
      (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 := by
  unfold lowerProgram fromIR
  rw [h]
  rfl

theorem lowerFunctions_step {p : Program} {candidate : AllocationCandidate} {fn : Function}
    {fresh : Nat} {head : BuildState}
    (h : lowerFunctionState p candidate fn fresh = .ok head) (rest : List Function) :
    lowerFunctions p candidate (fn::rest) fresh = (do
      let tail ← lowerFunctions p candidate rest head.fresh
      return appendFunction head tail) := by
  rw [lowerFunctions, h]
  rfl

theorem gatherLabels_append (head tail : List Item) (pc : Nat) (labels : Labels) :
    gatherLabels (head++tail) pc labels = (do
      let (next,finish) ← gatherLabels head pc labels
      gatherLabels tail finish next) := by
  induction head generalizing pc labels with
  | nil => rfl
  | cons item head ih =>
    cases item <;> simp only [List.cons_append, gatherLabels]
    all_goals split <;> simp_all [bind, Except.bind]

theorem gatherLabels_append_ok {head : List Item} {pc : Nat} {labels : Labels}
    {next : Labels × Nat} (h : gatherLabels head pc labels = .ok next) (tail : List Item) :
    gatherLabels (head++tail) pc labels = gatherLabels tail next.2 next.1 := by
  rw [gatherLabels_append, h]
  rfl

def itemBytes : List Item → Nat
  | [] => 0
  | .label _::rest => itemBytes rest
  | _::rest => 4+itemBytes rest

theorem resolveItems_append (code all : Labels) (head tail : List Item) (pc : Nat) :
    resolveItems code all (head++tail) pc = (do
      let a ← resolveItems code all head pc
      let b ← resolveItems code all tail (pc+itemBytes head)
      return a++b) := by
  induction head generalizing pc with
  | nil =>
    cases h : resolveItems code all tail pc <;>
      simp [resolveItems, itemBytes, h, bind, Except.bind, pure, Except.pure]
  | cons item head ih =>
    cases item with
    | label name =>
      simpa [resolveItems, resolveItem, itemBytes, bind, Except.bind, pure, Except.pure] using ih pc
    | instruction instruction =>
      cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, Nat.add_assoc, Nat.add_comm 4,
          bind, Except.bind, pure, Except.pure]
    | branch link target | branchCond cond target | compareBranch width nz reg target =>
      cases hr : relativeLabel code pc target <;>
        cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, Nat.add_assoc, Nat.add_comm 4,
          bind, Except.bind, pure, Except.pure]
    | adr reg target =>
      cases hr : relativeLabel all pc target <;>
        cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, Nat.add_assoc, Nat.add_comm 4,
          bind, Except.bind, pure, Except.pure]

theorem resolveItems_append_ok {code all : Labels} {head : List Item} {pc : Nat}
    {instructions : List Arm64.Instr} (h : resolveItems code all head pc = .ok instructions)
    (tail : List Item) :
    resolveItems code all (head++tail) pc = (do
      let rest ← resolveItems code all tail (pc+itemBytes head)
      return instructions++rest) := by
  rw [resolveItems_append, h]
  rfl

theorem mapM_append_ok {α β : Type} {f : α → LowerM β} {head : List α} {values : List β}
    (h : head.mapM f = .ok values) (tail : List α) :
    (head++tail).mapM f = (do
      let rest ← tail.mapM f
      return values++rest) := by
  rw [List.mapM_append, h]
  rfl

theorem resolve_of_parts (pools : List FragmentV1Machine.PoolOffset) (symbolic : BuildState)
    (next : Labels × Nat) (all : Labels) (spec : Resolved)
    (hg : gatherLabels symbolic.items 0 {} = .ok next)
    (ha : withPools next.1 pools = .ok all)
    (hi : resolveItems next.1 all symbolic.items 0 = .ok spec.instructions)
    (hn : symbolic.nodes.mapM (resolveNode next.1) = .ok spec.nodes)
    (hc : symbolic.calls.mapM (resolveCall next.1) = .ok spec.calls) :
    resolve pools symbolic = .ok spec := by
  cases next with
  | mk labels bytes =>
    simp only [resolve, hg, ha, hi, hn, hc, bind, Except.bind, pure, Except.pure]

#print axioms resolveItems_append
#print axioms resolve_of_parts
end Validator.Lower.FragmentV1.Certificate
