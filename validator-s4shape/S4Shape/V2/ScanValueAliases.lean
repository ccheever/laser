import S4Shape.V2.ScanValueSupport

-- @ref LLP 0002.003#118-s4-the-route — validate the scalar environment carried by forwardIR without normalizing a whole scan.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1
open Hoare.CoreRules
open Hoare.CoreRules.Symbolic (Sound)
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Every retained alias denotes the current value of its scalar cell. Requiring
all members makes filtering sound even for environments with duplicate keys. -/
def AliasValues (f : Frame) (s : State) (env : Rewrite.Env) : Prop :=
  ∀ name replacement, (name,replacement) ∈ env →
    f.read s name = eval f s replacement

private theorem lookup_member (found : env.lookup name = some replacement) :
    (name,replacement) ∈ (env : Rewrite.Env) := by
  obtain ⟨before,after,shape,_⟩ := List.lookup_eq_some_iff.mp found
  simp [shape]

theorem alias_subst_reads (aliases : AliasValues f s env) :
    SubstReads f s f s env := by
  intro name value success
  cases found : env.lookup name with
  | none => simpa only [found,Option.getD_none,eval] using success
  | some replacement =>
    simpa only [found,Option.getD_some] using
      (aliases name replacement (lookup_member found)).symm.trans success

theorem alias_eval_sound (aliases : AliasValues f s env) (e : Expr) :
    Sound (eval f s e) (eval f s (Rewrite.subst env e)) :=
  subst_eval_sound f s f s env (alias_subst_reads aliases) (fun _ => .refl _) e

/-- The actual invalidate predicate removes aliases both to the overwritten
cell and to expressions depending on it. CellDistinct proves all other reads
survive the write in the real cell machine. -/
theorem invalidate_aliases (aliases : AliasValues f s env)
    (separate : CellDistinct f) (binding : f.binding name = .ok b) (value : Value) :
    AliasValues f (s.setCell b.cell value) (Rewrite.invalidate name env) := by
  intro key replacement member
  have selected : (key,replacement) ∈ env ∧
      (key != name && !(Rewrite.exprNames replacement).contains name) = true := by
    simpa only [Rewrite.invalidate,List.mem_filter] using member
  have dependencies : key ≠ name ∧ name ∉ Rewrite.exprNames replacement := by
    simpa using selected.2
  rw [read_setCell_other separate binding dependencies.1,
    eval_setCell_unread f s replacement separate binding dependencies.2 value]
  exact aliases key replacement selected.1

/-- A forwarded assignment adds its alias only after invalidation, and only
when the right-hand side omits the overwritten name. This is the snapshot
condition implemented by forwardIR. -/
theorem assign_aliases (aliases : AliasValues f s env)
    (separate : CellDistinct f) (binding : f.binding name = .ok b)
    (unread : name ∉ Rewrite.exprNames replacement)
    (evaluated : eval f s replacement = .ok value) :
    AliasValues f (s.setCell b.cell value)
      ((name,replacement) :: Rewrite.invalidate name env) := by
  intro key rhs member
  rcases List.mem_cons.mp member with same | old
  · cases same
    rw [read_setCell_same binding,
      eval_setCell_unread f s replacement separate binding unread value,evaluated]
  · exact invalidate_aliases aliases separate binding value key rhs old

/-- An empty alias environment is valid for every machine state. -/
theorem aliases_empty (f : Frame) (s : State) : AliasValues f s [] := by
  intro name replacement impossible
  contradiction

#print axioms alias_subst_reads
#print axioms alias_eval_sound
#print axioms invalidate_aliases
#print axioms assign_aliases
end S4Shape.V2.ScanValues
