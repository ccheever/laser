import S4Shape.V2.ScanJoint.OrdinaryTrace

-- @ref LLP 0002.003#118-s4-the-route — return the common store witness from the same unchanged-body simulation that proves values, memory and safety.
namespace S4Shape.V2.ScanJoint.HelperTrace
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}

structure Runs (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) where
  values : List Value
  frozenExit : Config
  variantExit : Config
  frozenCount : Nat
  variantCount : Nat
  frozenRun : Segment lexerS3 fn.body i.frozen .returned values frozenExit frozenCount
  variantRun : Segment q fn.body i.variant .returned values variantExit variantCount
  frozenSafe : AccessSafe lexerS3 i.af frozenCount {i.frozen with todo := .stmt fn.body :: i.frozen.todo}
  variantSafe : AccessSafe q i.av variantCount {i.variant with todo := .stmt fn.body :: i.variant.todo}
  frozenImmutable : ImmutablePreserved lexerS3 i.af i.frozen.state.mem frozenExit.state.mem
  variantImmutable : ImmutablePreserved q i.av i.variant.state.mem variantExit.state.mem
  exitPair : ExitPair fn fn (Public i.af) (writes i.af i.frozen) mutable
    i.frozen i.variant i.entries frozenExit variantExit
  stores : Stores i frozenExit variantExit

def TracedRefines (q : Program) (fn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  ∀ i : Invocation q fn fn P, Nonempty (Runs writes mutable i)

theorem traced_refines (traced : TracedRefines q fn P writes mutable) :
    Callee.FunctionRefines q fn fn P writes mutable := by
  intro af av c d pre entries same contract pools
  obtain ⟨run⟩ := traced ⟨af,av,c,d,pre,entries,same,contract,pools⟩
  exact ⟨run.values,run.frozenExit,run.variantExit,run.frozenCount,run.variantCount,
    run.frozenRun,run.variantRun,run.frozenSafe,run.variantSafe,run.frozenImmutable,run.variantImmutable,run.exitPair⟩

theorem traced_of_replay (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (frozen : FrozenReturns fn P writes mutable)
    (body : BodyRows q fn fn P writes mutable (Callee.Sync writes mutable))
    (internal : ∀ i : Invocation q fn fn P,
      InternalReplay lexerS3 q i.av (Related writes mutable i) (LocalStop i))
    (calls : ∀ i : Invocation q fn fn P,
      CallsReplay lexerS3 q i.av (Related writes mutable i) (LocalStop i)) :
    TracedRefines q fn P writes mutable := by
  intro i
  obtain ⟨run⟩ := frozen i.af i.frozen i.pre
  have stopped : LocalStop i run.exit := by
    refine ⟨run.effect.1,run.effect.2.1,?_⟩
    cases run.segment with
    | returned path pending scope evaluated => exact ⟨_,_,pending⟩
  have initial : Related writes mutable i
      {i.frozen with todo := .stmt fn.body :: i.frozen.todo}
      {i.variant with todo := .stmt fn.body :: i.variant.todo} :=
    ⟨body.initial i,[],.refl _,.refl _⟩
  obtain ⟨u,⟨prefix_⟩,pair,stores⟩ := replay_path lexerS3 q i.av (Related writes mutable i)
    (LocalStop i) (internal i) (calls i) run.segment.path initial stopped
  obtain ⟨⟨es,rest,pending,evaluated⟩,scope⟩ := body.returned i run.values run.exit u run.count run.segment pair
  have variant : Segment q fn.body i.variant .returned run.values u prefix_.count :=
    .returned prefix_.steps pending scope evaluated
  have formals : ∀ name ∈ fn.params.flatMap paramNames,
      run.exit.frame.read run.exit.state name = u.frame.read u.state name := fun name _ => pair.reads name
  exact ⟨⟨run.values,run.exit,u,run.count,prefix_.count,run.segment,variant,
    run.safe,prefix_.safe,run.immutable,prefix_.immutable,
    ⟨pair.memory,formals,caller_cells_equal i.entries run.effect pair.variantEffect formals,run.effect,pair.variantEffect⟩,
    stores⟩⟩

theorem readonly_traced
    (refines : Callee.FunctionRefines q fn fn P (fun _ _ _ => False) []) :
    TracedRefines q fn P (fun _ _ _ => False) [] := by
  intro i
  obtain ⟨vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  have traceF := trace_nil_of_effect
    (show ScanProgress.Path lexerS3 i.af {i.frozen with todo := .stmt fn.body :: i.frozen.todo} t from
      ⟨n,runF.path,safeF,immutableF,exit_.2.2.2.1.1,exit_.2.2.2.1.2.1⟩) exit_.2.2.2.1
  have traceV := trace_nil_of_effect
    (show ScanProgress.Path q i.av {i.variant with todo := .stmt fn.body :: i.variant.todo} u from
      ⟨k,runV.path,safeV,immutableV,exit_.2.2.2.2.1,exit_.2.2.2.2.2.1⟩) exit_.2.2.2.2
  exact ⟨⟨vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_,[],traceF,traceV⟩⟩

theorem traced_call_cut
    (pair : Related parentWrites parentMutable parent c d)
    (setup : PreparedPair q fn fn P c d)
    (run : Runs writes mutable setup.entry)
    (path : Steps lexerS3 budget c final)
    (sameInput : setup.entry.av = parent.av)
    (resume : ResumeAligned setup writes mutable (Callee.Sync parentWrites parentMutable parent) budget) :
    Nonempty (Cut lexerS3 q parent.av (Related parentWrites parentMutable parent) c d final budget) := by
  obtain ⟨f,v,returnedF,returnedV,after_,bounded⟩ := resume run.values run.frozenExit run.variantExit
    run.frozenCount run.variantCount run.frozenRun run.variantRun run.exitPair
  have frozenPrefix := call_steps setup.frozen run.frozenRun returnedF
  obtain ⟨variantPrefix⟩ := call_prefix setup.variant run.variantRun run.variantSafe run.variantImmutable returnedV
  obtain ⟨ws,traceF,traceV⟩ := run.stores
  have stores := stores_trans pair.2
    ⟨ws,ScanMemory.call_trace setup.frozen traceF returnedF,ScanMemory.call_trace setup.variant traceV returnedV⟩
  exact ⟨⟨run.frozenCount+2,by omega,bounded,f,v,frozenPrefix,
    Callee.cancel_prefix frozenPrefix path bounded,sameInput ▸ variantPrefix,after_,stores⟩⟩

#print axioms traced_of_replay
#print axioms traced_call_cut
end S4Shape.V2.ScanJoint.HelperTrace
