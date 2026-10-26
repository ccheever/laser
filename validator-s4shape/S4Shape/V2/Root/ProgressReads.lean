import S4Shape.V2.Root.ProgressSubst

/-!
[inferred] Dependency and alias invalidation facts for the actual forwardIR
pass. They apply before dead-local removal; establishing the retained-local
relation through compact and collapse is still required.
-- @ref LLP 0002.003#118-s4-the-route — preserve symbolic aliases when a distinct local cell is assigned.
-/
namespace S4Shape.V2.RootProgress.PureReplay
open Validator Showcase.FragmentV1 Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false

mutual
theorem eval_congr_reads (f : Frame) (s : State) (g : Frame) (t : State)
    (lengths : ∀ name, eval f s (.len name) = eval g t (.len name)) (e : Expr)
    (reads : ∀ name ∈ Rewrite.exprNames e, f.read s name = g.read t name) :
    eval f s e = eval g t e := by
  cases e with
  | «local» name => exact reads name (by simp [Rewrite.exprNames])
  | lit value => rfl
  | len name => exact lengths name
  | unary op sign e | boolNot e | cast width sign e | inRange sign e lo hi =>
    have equal := eval_congr_reads f s g t lengths e (by simpa only [Rewrite.exprNames] using reads)
    simp only [eval,equal]
  | binary op sign a b | andThen a b | orElse a b | safe op sign a b lo hi =>
    have left := eval_congr_reads f s g t lengths a (fun name member =>
      reads name (by simp only [Rewrite.exprNames,List.mem_append]; exact Or.inl member))
    have right := eval_congr_reads f s g t lengths b (fun name member =>
      reads name (by simp only [Rewrite.exprNames,List.mem_append]; exact Or.inr member))
    simp only [eval,left,right]
  | lane op es =>
    have equal := evalList_congr_reads f s g t lengths es (by simpa only [Rewrite.exprNames] using reads)
    simp only [eval,equal]
theorem evalList_congr_reads (f : Frame) (s : State) (g : Frame) (t : State)
    (lengths : ∀ name, eval f s (.len name) = eval g t (.len name)) (es : List Expr)
    (reads : ∀ name ∈ es.flatMap Rewrite.exprNames, f.read s name = g.read t name) :
    evalList f s es = evalList g t es := by
  cases es with
  | nil => rfl
  | cons e es =>
    have first := eval_congr_reads f s g t lengths e (fun name member =>
      reads name (by simp only [List.flatMap_cons,List.mem_append]; exact Or.inl member))
    have rest := evalList_congr_reads f s g t lengths es (fun name member =>
      reads name (by simp only [List.flatMap_cons,List.mem_append]; exact Or.inr member))
    simp only [evalList,first,rest]
end

theorem eval_setCell_other (f : Frame) (s : State) (name : Name) (binding : Binding)
    (value : Value) (e : Expr) (distinct : CellDistinct f)
    (found : f.binding name = .ok binding) (unused : name ∉ Rewrite.exprNames e) :
    eval f (s.setCell binding.cell value) e = eval f s e := by
  apply eval_congr_reads f (s.setCell binding.cell value) f s (fun _ => rfl) e
  intro other member
  exact read_setCell_other distinct found (by intro same; subst other; exact unused member)

def EnvValid (f : Frame) (s : State) (env : Rewrite.Env) : Prop :=
  ∀ name e, (name,e) ∈ env → eval f s e = f.read s name

theorem env_valid_nil (f : Frame) (s : State) : EnvValid f s [] := by
  intro name e member
  contradiction

theorem env_valid_invalidate (f : Frame) (s : State) (env : Rewrite.Env)
    (name : Name) (binding : Binding) (value : Value) (distinct : CellDistinct f)
    (found : f.binding name = .ok binding) (valid : EnvValid f s env) :
    EnvValid f (s.setCell binding.cell value) (Rewrite.invalidate name env) := by
  intro other e member
  obtain ⟨member,retained⟩ := List.mem_filter.mp member
  have different : other ≠ name := by
    simpa using (Bool.and_eq_true_iff.mp retained).1
  have unused : name ∉ Rewrite.exprNames e := by
    simpa using (Bool.and_eq_true_iff.mp retained).2
  rw [eval_setCell_other f s name binding value e distinct found unused,valid other e member,
    read_setCell_other distinct found different]

theorem env_valid_assign (f : Frame) (s : State) (env : Rewrite.Env)
    (name : Name) (binding : Binding) (value : Value) (expression : Expr)
    (distinct : CellDistinct f) (found : f.binding name = .ok binding)
    (valid : EnvValid f s env) (unused : name ∉ Rewrite.exprNames expression)
    (evaluated : eval f s expression = .ok value) :
    EnvValid f (s.setCell binding.cell value)
      ((name,expression) :: Rewrite.invalidate name env) := by
  intro other e member
  rcases List.mem_cons.mp member with equal | member
  · cases equal
    rw [eval_setCell_other f s name binding value expression distinct found unused,evaluated,
      read_setCell_same found]
  · exact env_valid_invalidate f s env name binding value distinct found valid other e member

theorem subst_reads_of_env_valid (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (equal : ∀ name, f.read s name = g.read t name)
    (valid : EnvValid g t env) : SubstReads env f s g t := by
  intro name value read
  have readV : g.read t name = .ok value := (equal name).symm.trans read
  cases lookup : env.lookup name with
  | none => simpa only [lookup,Option.getD,eval] using readV
  | some expression =>
    have member : (name,expression) ∈ env := by
      obtain ⟨before,after,split,_⟩ := List.lookup_eq_some_iff.mp lookup
      rw [split]
      simp
    simpa only [lookup,Option.getD] using (valid name expression member).trans readV

theorem forward_assign_env_valid (f : Frame) (s : State) (env : Rewrite.Env)
    (taken : List Name) (name : Name) (binding : Binding) (expression : Expr) (value : Value)
    (distinct : CellDistinct f) (found : f.binding name = .ok binding)
    (valid : EnvValid f s env) (evaluated : eval f s (Rewrite.subst env expression) = .ok value) :
    EnvValid f (s.setCell binding.cell value)
      (Rewrite.forwardIR taken (.assign name expression) env).2 := by
  simp only [Rewrite.forwardIR]
  split
  · rename_i allowed
    have unused : name ∉ Rewrite.exprNames (Rewrite.subst env expression) := by
      have absent := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp allowed).1).2
      simpa using absent
    exact env_valid_assign f s env name binding value _ distinct found valid unused evaluated
  · exact env_valid_invalidate f s env name binding value distinct found valid

#print axioms eval_congr_reads
#print axioms env_valid_invalidate
#print axioms env_valid_assign
#print axioms forward_assign_env_valid
end S4Shape.V2.RootProgress.PureReplay
