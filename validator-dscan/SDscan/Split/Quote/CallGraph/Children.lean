import SDscan.Split.Quote.CallGraph.Metadata

/-! [inferred] Interpret successor coverage and context-specific RET tags.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact initialized returns restrict the real source control flow.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def Covered (row : Node) (facts : Abs) (j : Nat) : Prop := ∃ context, child row (transfer row.index facts) j context = true

theorem ordinary_children (id : Nat) (bound : id < nodeCount) (facts : Abs)
    (known : (node id).before = some facts) (notRet : registerBranch (Dead.code (node id).index) = false) :
    ∀ j ∈ Dead.next (node id).index, Covered (node id) facts j := by
  have check := (Bool.and_eq_true_iff.mp (point_checked id bound)).2
  rw [known] at check
  have successors := (Bool.and_eq_true_iff.mp check).2
  generalize actual : Dead.code (node id).index = instruction at notRet successors ⊢
  cases instruction
  all_goals first | (intro j member; exact ⟨_,List.all_eq_true.mp successors j member⟩) | skip
  case branchReg r ret => contradiction
  case branch link off =>
    cases link <;> intro j member <;> exact ⟨_,List.all_eq_true.mp successors j member⟩

theorem return_children (id : Nat) (bound : id < nodeCount) (facts : Abs)
    (known : (node id).before = some facts) (actual : Dead.code (node id).index = .branchReg 30 true) :
    facts.lr = some .host ∨ ∃ j, facts.lr = some (.point j) ∧ Covered (node id) facts j := by
  have check := (Bool.and_eq_true_iff.mp (point_checked id bound)).2
  rw [known] at check
  have successors := (Bool.and_eq_true_iff.mp check).2
  rw [actual] at successors
  cases context : (node id).context.reverse with
  | nil => exact Or.inl (beq_iff_eq.mp (by simpa only [context] using successors))
  | cons caller rest =>
    have parts := Bool.and_eq_true_iff.mp (by simpa only [context] using successors)
    exact Or.inr ⟨caller+1,beq_iff_eq.mp parts.1,_,parts.2⟩

end SDscan.Split.Quote.CallGraph
