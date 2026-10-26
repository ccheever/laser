import S4Shape.V2.Root.ProgressOutput

/-!
[inferred] Replay finite frozen paths, permitting zero or many variant steps
per frozen step. Safety is carried on each actual replayed prefix; initialized
public output is retained at the common returned endpoint.
-- @ref LLP 0002.003#118-s4-the-route — simulate the completed frozen execution rather than introduce a second resource contract.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure ReplayPrefix (a : EntryInput) (before after : Config) where
  count : Nat
  steps : Steps shapeProgram count before after
  safe : AccessSafe shapeProgram a count before
  immutable : ImmutablePreserved shapeProgram a before.state.mem after.state.mem

namespace ReplayPrefix

def refl (a : EntryInput) (c : Config) : ReplayPrefix a c c :=
  ⟨0,.refl c,True.intro,fun _ _ _ _ _ => rfl⟩

def trans (first : ReplayPrefix a c d) (second : ReplayPrefix a d e) :
    ReplayPrefix a c e :=
  ⟨first.count+second.count,first.steps.trans second.steps,
    access_safe_append first.steps first.safe second.safe,
    immutable_trans first.immutable second.immutable⟩

end ReplayPrefix

/-- The replay witnesses one run and initialized public output. Byte equality
and private local-cell agreement remain separate root rows. -/
structure ReplayResult (af av : EntryInput) (frozen : Result) (d : Config)
    extends VariantRun av d where
  outcome : result.outcome = frozen.outcome
  initialized : PublicInitialized af frozen.config result.config
  safe : AccessSafe shapeProgram av fuel d
  immutable : ImmutablePreserved shapeProgram av d.state.mem result.config.state.mem

def ReplayResult.prepend (prefix_ : ReplayPrefix av c d)
    (tail : ReplayResult af av frozen d) : ReplayResult af av frozen c where
  fuel := prefix_.count+tail.fuel
  result := tail.result
  values := tail.values
  run := (prefix_.steps.run_eq tail.fuel).trans tail.run
  returned := tail.returned
  outcome := tail.outcome
  initialized := tail.initialized
  safe := access_safe_append prefix_.steps prefix_.safe tail.safe
  immutable := immutable_trans prefix_.immutable tail.immutable

/-- A local next-state obligation. A dead frozen assignment can stutter;
an optimized predicate preparation can take multiple variant steps. -/
def NextReplay (related : Config → Config → Prop) (av : EntryInput) : Prop :=
  ∀ c d t, related c d → step lexerS3 c = .next t →
    ∃ u, Nonempty (ReplayPrefix av d u) ∧ related t u

/-- A local return obligation, not a whole-function completion assumption. -/
def ReturnReplay (related : Config → Config → Prop) (af av : EntryInput) : Prop :=
  ∀ c d t values, related c d → step lexerS3 c = .halt (.returned values) t →
    Nonempty (ReplayResult af av ⟨.returned values,t⟩ d)

theorem replay_returned (related : Config → Config → Prop) (af av : EntryInput)
    (next : NextReplay related av) (finish : ReturnReplay related af av)
    (fuel : Nat) (c d : Config) (frozen : Result) (pair : related c d)
    (executed : run lexerS3 fuel c = frozen)
    (returned : ∃ values, frozen.outcome = .returned values) :
    Nonempty (ReplayResult af av frozen d) := by
  induction fuel generalizing c d with
  | zero =>
    obtain ⟨values,valuesEq⟩ := returned
    have exhausted : frozen.outcome = .exhausted := by rw [← executed]; rfl
    simp [exhausted] at valuesEq
  | succ fuel ih =>
    cases first : step lexerS3 c with
    | next t =>
      obtain ⟨u,⟨prefix_⟩,paired⟩ := next c d t pair first
      have rest : run lexerS3 fuel t = frozen := by simpa only [run,first] using executed
      obtain ⟨tail⟩ := ih t u paired rest
      exact ⟨tail.prepend prefix_⟩
    | halt outcome t =>
      have result : (⟨outcome,t⟩ : Result) = frozen := by
        simpa only [run,first] using executed
      obtain ⟨values,valuesEq⟩ := returned
      have out : outcome = .returned values := (congrArg Result.outcome result).trans valuesEq
      subst outcome
      exact result ▸ finish c d t values pair first

/-- Local return lifting needs only expression evaluation, result types and
the empty root continuation. The actual return does not touch memory. -/
theorem replay_return_step (af av : EntryInput) (d t : Config) (expressions : List Expr)
    (values : List Value) (rest : List Task)
    (todo : d.todo = .stmt (.ret expressions) :: rest)
    (evaluated : evalList d.frame d.state expressions = .ok values)
    (arity : values.length = d.frame.results.length)
    (typed : (d.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true)
    (callers : d.callers = []) (initialized : PublicInitialized af t d) :
    Nonempty (ReplayResult af av ⟨.returned values,t⟩ d) := by
  let final := { d with todo := rest }
  have returns : returnValues final values = .ok (.halt (.returned values) final) := by
    simp [returnValues,final,arity,typed,callers,Pure.pure,Except.pure]
  have halt : step shapeProgram d = .halt (.returned values) final := by
    have h := step_return shapeProgram final expressions values (.halt (.returned values) final)
      evaluated returns
    have restore : { final with todo := .stmt (.ret expressions) :: final.todo } = d := by
      cases d
      simp_all [final]
    exact restore ▸ h
  exact ⟨{
    fuel := 1
    result := ⟨.returned values,final⟩
    values := values
    run := by simp [run,halt]
    returned := rfl
    outcome := rfl
    initialized := initialized
    safe := by simp only [AccessSafe,halt]; exact Or.inl rfl
    immutable := fun _ _ _ _ _ => rfl }⟩

/-- The only remaining root-specific work is an initial control relation and
its local next/return simulation. No independent output/protection row occurs. -/
structure StepRows (related : EntryInput → EntryInput → Config → Config → Prop) : Prop where
  initial : AtRootEntries fun af av c d _ => Started d → related af av c d
  next : EmitRefines → ScanRefines → ∀ af av, NextReplay (related af av) av
  returned : EmitRefines → ScanRefines → ∀ af av, ReturnReplay (related af av) af av

#print axioms replay_returned
#print axioms replay_return_step
end S4Shape.V2.RootProgress
