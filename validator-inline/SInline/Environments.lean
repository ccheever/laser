import SInline.SymbolicAlpha

-- @ref LLP 0002.003#118-s4-the-route — stale cloned homes are harmless when successful source reads are preserved.
namespace SInline.Alpha
open Validator Showcase.FragmentV1 Hoare.Symbolic

def EnvRelation (names : Name → Name) (source target : Hoare.Symbolic.Env) : Prop :=
  ∀ n, Sound (Hoare.Symbolic.read source n) (Hoare.Symbolic.read target (names n))

theorem read_cons_same (env : Hoare.Symbolic.Env) (n : Name) (v : Value) :
    Hoare.Symbolic.read ((n,v)::env) n = .ok v := by
  simp [Hoare.Symbolic.read,Option.toExcept]

theorem read_cons_other (env : Hoare.Symbolic.Env) (n m : Name) (v : Value) (distinct : m ≠ n) :
    Hoare.Symbolic.read ((n,v)::env) m = Hoare.Symbolic.read env m := by
  simp [Hoare.Symbolic.read,distinct,Ne.symm distinct]

theorem EnvRelation.cons (related : EnvRelation names source target)
    (injective : Function.Injective names) :
    EnvRelation names ((n,v)::source) ((names n,v)::target) := by
  intro m w value
  by_cases same : m = n
  · subst m
    rw [read_cons_same] at value
    cases value
    exact read_cons_same _ _ _
  · rw [read_cons_other _ _ _ _ same] at value
    rw [read_cons_other _ _ _ _ (fun eq => same (injective eq))]
    exact related m w value

def TrackedRelation {σ τ : Type} (names : Name → Name) (model : σ → τ → Prop)
    (s : Hoare.Symbolic.Env × σ) (t : Hoare.Symbolic.Env × τ) : Prop :=
  EnvRelation names s.1 t.1 ∧ model s.2 t.2

def renameEnv (names : Name → Name) (env : Hoare.Symbolic.Env) : Hoare.Symbolic.Env :=
  env.map fun (n,v) => (names n,v)

theorem renameEnv_related (names : Name → Name) (injective : Function.Injective names)
    (env : Hoare.Symbolic.Env) : EnvRelation names env (renameEnv names env) := by
  induction env with
  | nil => intro n v h; contradiction
  | cons pair env ih =>
    rcases pair with ⟨n,v⟩
    exact ih.cons injective

theorem executionMap {σ τ : Type} {names buffers : Name → Name}
    {locals targetLocals : List Local} {readonly targetReadonly : List Name}
    {lengths targetLengths : Name → EvalM Value}
    {atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow)}
    {targetAtom : (Hoare.Symbolic.Env × τ) → Stmt → EvalM ((Hoare.Symbolic.Env × τ) × Flow)}
    {model : σ → τ → Prop}
    (injective : Function.Injective names)
    (lengthMap : ∀ n, Sound (lengths n) (targetLengths (buffers n)))
    (declarations : ∀ n d, locals.find? (·.name == n) = some d →
      ∃ e, targetLocals.find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (writable : ∀ n, n ∉ readonly → names n ∉ targetReadonly)
    (atomic : ∀ s t stmt s' out, TrackedRelation names model s t → atom s stmt = .ok (s',out) →
      ∃ t', targetAtom t (statement names buffers stmt) = .ok (t',out) ∧ TrackedRelation names model s' t') :
    ExecutionMap names buffers locals targetLocals readonly targetReadonly lengths targetLengths atom targetAtom
      (TrackedRelation names model) where
  reads := fun _ _ h => h.1
  lengths := lengthMap
  declarations := declarations
  writable := writable
  assign := fun _ _ _ _ h => ⟨h.1.cons injective,h.2⟩
  atomic := atomic

#print axioms EnvRelation.cons
#print axioms executionMap
end SInline.Alpha
