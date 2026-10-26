import S4Shape.V2.ScanValueSubst

-- @ref LLP 0002.003#118-s4-the-route — invalidate forwarded expressions exactly when their scalar dependencies change.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

mutual
/-- Equality is required only on the locals actually mentioned by an expression.
This supports dead-local removal: the rest of either frame is unrestricted. -/
theorem eval_reads_congr (f : Frame) (s : State) (g : Frame) (t : State) (e : Expr)
    (reads : ∀ name ∈ Rewrite.exprNames e, f.read s name = g.read t name)
    (lengths : ∀ name, eval f s (.len name) = eval g t (.len name)) :
    eval f s e = eval g t e := by
  cases e <;> simp only [Rewrite.exprNames] at reads
  case «local» name => exact reads name (by simp [Rewrite.exprNames])
  case lit v => rfl
  case len name => exact lengths name
  case unary op sign e =>
    simp only [eval]
    rw [eval_reads_congr f s g t e reads lengths]
  case binary op sign a b =>
    simp only [eval]
    rw [eval_reads_congr f s g t a (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths,
      eval_reads_congr f s g t b (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths]
  case andThen a b =>
    simp only [eval]
    rw [eval_reads_congr f s g t a (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths,
      eval_reads_congr f s g t b (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths]
  case orElse a b =>
    simp only [eval]
    rw [eval_reads_congr f s g t a (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths,
      eval_reads_congr f s g t b (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths]
  case boolNot e =>
    simp only [eval]
    rw [eval_reads_congr f s g t e reads lengths]
  case cast w sign e =>
    simp only [eval]
    rw [eval_reads_congr f s g t e reads lengths]
  case inRange sign e lo hi =>
    simp only [eval]
    rw [eval_reads_congr f s g t e reads lengths]
  case safe op sign a b lo hi =>
    simp only [eval]
    rw [eval_reads_congr f s g t a (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths,
      eval_reads_congr f s g t b (fun name h => reads name (by simp [Rewrite.exprNames,h])) lengths]
  case lane op es =>
    simp only [eval]
    rw [evalList_reads_congr f s g t es reads lengths]

theorem evalList_reads_congr (f : Frame) (s : State) (g : Frame) (t : State) (es : List Expr)
    (reads : ∀ name ∈ es.flatMap Rewrite.exprNames, f.read s name = g.read t name)
    (lengths : ∀ name, eval f s (.len name) = eval g t (.len name)) :
    evalList f s es = evalList g t es := by
  cases es with
  | nil => rfl
  | cons e es =>
    simp only [evalList]
    rw [eval_reads_congr f s g t e (fun name h => reads name (by simp [h])) lengths,
      evalList_reads_congr f s g t es (fun name h => reads name (by simp [h])) lengths]
end

/-- A write cannot invalidate an alias whose expression omits the written name.
CellDistinct supplies the actual cell separation, rather than trusting spelling. -/
theorem eval_setCell_unread (f : Frame) (s : State) (e : Expr)
    (separate : CellDistinct f) (binding : f.binding name = .ok b)
    (unread : name ∉ Rewrite.exprNames e) (value : Value) :
    eval f (s.setCell b.cell value) e = eval f s e := by
  apply eval_reads_congr
  · intro other member
    apply read_setCell_other separate binding
    intro same
    exact unread (same ▸ member)
  · intro; rfl

#print axioms eval_reads_congr
#print axioms evalList_reads_congr
#print axioms eval_setCell_unread
end S4Shape.V2.ScanValues
