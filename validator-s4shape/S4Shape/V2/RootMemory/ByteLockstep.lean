import S4Shape.V2.RootMemory.TraceAssembly
import Validator.Showcase.LexerCore.Effects

-- @ref LLP 0002.003#118-s4-the-route — replay literal prefixes while retaining public bytes and the actual write footprint.
namespace S4Shape.V2.RootMemory.ByteLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 1000000

/-- A prefix may include a whole helper call. Its byte effect can come from
the helper's ExitPair; equality of its internal store trace is unnecessary. -/
structure Prefix (allowed : Addr → Prop) (d u : Config) where
  count : Nat
  path : Steps shapeProgram count d u
  bytes : ByteEffect allowed d.state u.state

def Prefix.trans (first : Prefix allowed c d) (second : Prefix allowed d e) :
    Prefix allowed c e :=
  ⟨first.count+second.count,first.path.trans second.path,first.bytes.trans second.bytes⟩

structure Chunk (allowed : Addr → Prop) (c d t u : Config) where
  count : Nat
  positive : 0 < count
  frozen : Steps lexerS3 count c t
  variant : Prefix allowed d u

structure Replayed (visible allowed : Addr → Prop) (frozen : Result) (d : Config) where
  fuel : Nat
  result : Result
  run : Showcase.FragmentV1.run shapeProgram fuel d = result
  outcome : result.outcome = frozen.outcome
  memory : PublicEqual visible frozen.config result.config
  bytes : ByteEffect allowed d.state result.config.state

def Replayed.prepend (prefix_ : Prefix allowed c d)
    (tail : Replayed visible allowed frozen d) : Replayed visible allowed frozen c :=
  ⟨prefix_.count+tail.fuel,tail.result,(prefix_.path.run_eq tail.fuel).trans tail.run,
    tail.outcome,tail.memory,prefix_.bytes.trans tail.bytes⟩

def Next (related : Config → Config → Prop) (allowed : Addr → Prop) : Prop :=
  ∀ c d, related c d → (∃ t, step lexerS3 c = .next t) →
    ∃ t u, Nonempty (Chunk allowed c d t u) ∧ related t u

def Returned (related : Config → Config → Prop) (visible allowed : Addr → Prop) : Prop :=
  ∀ c d t values, related c d → step lexerS3 c = .halt (.returned values) t →
    Nonempty (Replayed visible allowed ⟨.returned values,t⟩ d)

private theorem exhausted_of_prefix (path : Steps p count c t) (bound : fuel ≤ count) :
    (run p fuel c).outcome = .exhausted := by
  induction path generalizing fuel with
  | refl _ =>
    have : fuel = 0 := by omega
    subst fuel
    rfl
  | cons first _ ih =>
    cases fuel with
    | zero => rfl
    | succ fuel => simpa only [run,first] using ih (by omega)

theorem replay_returned (related : Config → Config → Prop) (visible allowed : Addr → Prop)
    (next : Next related allowed) (finish : Returned related visible allowed)
    (fuel : Nat) (c d : Config) (frozen : Result) (paired : related c d)
    (executed : run lexerS3 fuel c = frozen)
    (returned : ∃ values, frozen.outcome = .returned values) :
    Nonempty (Replayed visible allowed frozen d) := by
  induction fuel using Nat.strongRecOn generalizing c d with
  | ind fuel ih =>
    cases fuel with
    | zero =>
      obtain ⟨values,returned⟩ := returned
      have exhausted : frozen.outcome = .exhausted := by rw [← executed]; rfl
      simp [exhausted] at returned
    | succ fuel =>
      cases first : step lexerS3 c with
      | next middle =>
        obtain ⟨t,u,⟨chunk⟩,paired⟩ := next c d paired ⟨middle,first⟩
        have complete : (run lexerS3 (fuel+1) c).outcome ≠ .exhausted := by
          rw [executed]
          obtain ⟨values,returned⟩ := returned
          rw [returned]
          intro impossible
          cases impossible
        have bound : chunk.count < fuel+1 := by
          by_cases shorter : chunk.count < fuel+1
          · exact shorter
          · exact False.elim (complete (exhausted_of_prefix chunk.frozen (by omega)))
        have smaller : fuel+1-chunk.count < fuel+1 := by have := chunk.positive; omega
        have rest : run lexerS3 (fuel+1-chunk.count) t = frozen := by
          calc
            run lexerS3 (fuel+1-chunk.count) t =
                run lexerS3 (chunk.count+(fuel+1-chunk.count)) c := (chunk.frozen.run_eq _).symm
            _ = frozen := by rw [Nat.add_sub_of_le (Nat.le_of_lt bound)]; exact executed
        obtain ⟨tail⟩ := ih _ smaller t u paired rest
        exact ⟨tail.prepend chunk.variant⟩
      | halt outcome final =>
        have result : (⟨outcome,final⟩ : Result) = frozen := by simpa only [run,first] using executed
        obtain ⟨values,returned⟩ := returned
        have equal : outcome = .returned values := (congrArg Result.outcome result).trans returned
        subst outcome
        exact result ▸ finish c d final values paired first

/-- The terminal proof is a single literal return evaluation. It retains both
bytes and initialized bits and contributes an empty write/access delta. -/
theorem return_step (d t : Config) (expressions : List Expr) (values : List Value)
    (rest : List Task) (todo : d.todo = .stmt (.ret expressions) :: rest)
    (evaluated : evalList d.frame d.state expressions = .ok values)
    (arity : values.length = d.frame.results.length)
    (typed : (d.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true)
    (callers : d.callers = []) (bytes : PublicEqual visible t d) :
    Nonempty (Replayed visible allowed ⟨.returned values,t⟩ d) := by
  let final := {d with todo := rest}
  have returns : returnValues final values = .ok (.halt (.returned values) final) := by
    simp [returnValues,final,arity,typed,callers,Pure.pure,Except.pure]
  have halt : step shapeProgram d = .halt (.returned values) final := by
    have h := step_return shapeProgram final expressions values (.halt (.returned values) final)
      evaluated returns
    have restore : {final with todo := .stmt (.ret expressions) :: final.todo} = d := by
      cases d
      simp_all [final]
    exact restore ▸ h
  exact ⟨⟨1,⟨.returned values,final⟩,by simp [run,halt],rfl,bytes,.refl _ _⟩⟩

/-- The entry/control relation is explicit. Its memory component is the
existing PublicEqual relation, with no equality demanded of private locals. -/
structure LocalRows (related : EntryInput → EntryInput → Config → Config → Prop) : Prop where
  initial : AtRootEntries fun af av c d _ => Prepared d → related af av c d
  next : EmitRefines → ScanRefines → ∀ af av, Next (related af av) (rootWrites af)
  returned : EmitRefines → ScanRefines → ∀ af av,
    Returned (related af av) (Public af) (rootWrites af)
  cells : EmitRefines → ScanRefines → VariantCellFrame

theorem root_memory_of_local_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : LocalRows related) (emit : EmitRefines) (scan : ScanRefines) : RootMemoryAgrees := by
  intro af av c d pre entries same contract pools prepared runs
  obtain ⟨replayed⟩ := replay_returned (related af av) (Public af) (rootWrites af)
    (rows.next emit scan af av) (rows.returned emit scan af av)
    runs.frozenFuel c d runs.frozenResult
    (rows.initial af av c d pre entries same contract pools prepared)
    runs.frozenRun ⟨runs.frozenValues,runs.frozenReturn⟩
  have replayComplete : replayed.result.outcome ≠ .exhausted := by
    rw [replayed.outcome,runs.frozenReturn]
    intro impossible
    cases impossible
  have actualComplete : runs.variantResult.outcome ≠ .exhausted := by
    rw [runs.variantReturn]
    intro impossible
    cases impossible
  have endpoint := completed_results_equal shapeProgram d replayed.fuel runs.variantFuel
    replayed.result runs.variantResult replayed.run runs.variantRun replayComplete actualComplete
  have bytes : PublicEqual (Public af) runs.frozenResult.config runs.variantResult.config :=
    endpoint ▸ replayed.memory
  have byteEffect : ByteEffect (rootWrites af) d.state runs.variantResult.config.state :=
    endpoint ▸ replayed.bytes
  have basic := variant_basic_effects entries runs
  have variant := (rows.cells emit scan af av c d pre entries same contract pools prepared runs).with_bytes
    basic.1 basic.2.1 byteEffect
  have frozen := frozen_effect af c _ _ pre runs.frozenRun _ runs.frozenReturn
  have outcomes : runs.frozenResult.outcome = runs.variantResult.outcome :=
    replayed.outcome.symm.trans (congrArg Result.outcome endpoint)
  obtain ⟨_,m,valid,_⟩ := pre
  exact ⟨result_observation_equal valid same _ _ bytes outcomes _ _
    runs.frozenObserved runs.variantObserved,bytes,frozen,variant⟩

#print axioms replay_returned
#print axioms return_step
#print axioms root_memory_of_local_rows
end S4Shape.V2.RootMemory.ByteLockstep
