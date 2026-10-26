import S4Shape.Callee.PrepReturn
import S4Shape.Callee.Effects

/-!
[inferred] The remaining resumption facts are a caller-map correspondence,
a nonempty continuation, and lifting the callee footprint to the caller.
Checked returns, scalar agreement, public memory and frozen reachability are
constructed below from those facts and the original ExitPair.
-- @ref LLP 0002.003#118-s4-the-route — assemble resumed Sync without assuming a completed target caller execution.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

theorem CallSetup.callers (setup : CallSetup p fn caller base) :
    base.callers = ⟨caller.frame,setup.rest,setup.destinations⟩ :: caller.callers := by
  obtain ⟨_,_,_,actual,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  exact callers

theorem CallSetup.resumed {t resumed : Config} (setup : CallSetup p fn caller base)
    (scope : t.callers = base.callers) (returned : returnValues t vs = .ok (.next resumed)) :
    resumed.frame = caller.frame ∧ resumed.todo = setup.rest ∧ resumed.callers = caller.callers := by
  obtain ⟨saved,older,stack,_,_,_,frameEq,todoEq,callersEq⟩ := Frames.returnValues_next t resumed vs returned
  have same := List.cons.inj (stack.symm.trans (scope.trans setup.callers))
  obtain ⟨rfl,rfl⟩ := same
  exact ⟨frameEq,todoEq,callersEq⟩

theorem sync_call_continuation
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (setup : PreparedPair q fn vn Q c d) :
    ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧
      setup.variant.rest = tail ++ i.variant.todo ∧ TasksSupported caller tail ∧
      setup.variant.destinations = setup.frozen.destinations := by
  obtain ⟨active,nonempty,todoF,todoV,supported⟩ := paired.control
  cases active with
  | nil => exact False.elim (nonempty rfl)
  | cons task tail =>
    have first : task :: (tail ++ i.frozen.todo) =
        .stmt (.call setup.frozen.destinations setup.frozen.name setup.frozen.arguments setup.frozen.site) ::
          setup.frozen.rest := todoF.symm.trans setup.frozen.todo
    have second : task :: (tail ++ i.variant.todo) =
        .stmt (.call setup.variant.destinations setup.variant.name setup.variant.arguments setup.variant.site) ::
          setup.variant.rest := todoV.symm.trans setup.variant.todo
    have heads := (List.cons.inj first).1.symm.trans (List.cons.inj second).1
    have same := Stmt.call.inj (Task.stmt.inj heads)
    exact ⟨tail,(List.cons.inj first).2.symm,(List.cons.inj second).2.symm,
      fun t member => supported t (List.mem_cons_of_mem _ member),same.1.symm⟩

/-- This local footprint row contains no target execution premise. It receives
the two callee segments supplied by the family's refinement and the original
ExitPair, and lifts their checked returns to caller-relative Effects. -/
def CallEffectLift
    (i : Invocation q caller caller P) (setup : PreparedPair q fn vn Q c d)
    (parentWrites : EntryInput → Config → Addr → Prop) (parentMutable : List Name)
    (calleeWrites : EntryInput → Config → Addr → Prop) (calleeMutable : List Name) : Prop :=
  ∀ vs t u n k,
    Segment lexerS3 fn.body setup.entry.frozen .returned vs t n →
    Segment q vn.body setup.entry.variant .returned vs u k →
    ExitPair fn vn (Public setup.entry.af) (calleeWrites setup.entry.af setup.entry.frozen)
      calleeMutable setup.entry.frozen setup.entry.variant setup.entry.entries t u →
    ∀ resumedF resumedV,
      returnValues t vs = .ok (.next resumedF) → returnValues u vs = .ok (.next resumedV) →
      Effect caller c resumedF (parentWrites i.af i.frozen) parentMutable ∧
      Effect caller d resumedV (parentWrites i.af i.frozen) parentMutable

theorem sync_resume_of_exit
    {parentWrites : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync parentWrites parentMutable i c d)
    (setup : PreparedPair q fn vn Q c d)
    (sameResults : vn.results = fn.results) (aligned : CallerCellsAligned setup)
    (sameFrozenInput : setup.entry.af = i.af)
    (tail : List Task) (nonempty : tail ≠ []) (supported : TasksSupported caller tail)
    (restF : setup.frozen.rest = tail ++ i.frozen.todo)
    (restV : setup.variant.rest = tail ++ i.variant.todo)
    (destinations : setup.variant.destinations = setup.frozen.destinations)
    (calleeWrites : EntryInput → Config → Addr → Prop) (calleeMutable : List Name)
    (effects : CallEffectLift i setup parentWrites parentMutable calleeWrites calleeMutable)
    (frozen : Segment lexerS3 fn.body setup.entry.frozen .returned vs t n)
    (variant : Segment q vn.body setup.entry.variant .returned vs u k)
    (exit_ : ExitPair fn vn (Public setup.entry.af) (calleeWrites setup.entry.af setup.entry.frozen)
      calleeMutable setup.entry.frozen setup.entry.variant setup.entry.entries t u)
    (returnedF : returnValues t vs = .ok (.next resumedF)) :
    ∃ resumedV, returnValues u vs = .ok (.next resumedV) ∧ Sync parentWrites parentMutable i resumedF resumedV := by
  have shape : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl) := by
    rw [paired.frozenEffect.1,paired.variantEffect.1]
    exact i.entries.frozenReady.2.2.1.trans i.entries.variantReady.2.2.1.symm
  have distinctF : Hoare.CellDistinct c.frame := by
    rw [paired.frozenEffect.1]; exact i.entries.frozenReady.2.2.2.1
  have distinctV : Hoare.CellDistinct d.frame := by
    rw [paired.variantEffect.1]; exact i.entries.variantReady.2.2.2.1
  have scopeF : t.callers = setup.entry.frozen.callers := exit_.2.2.2.1.2.1
  have scopeV : u.callers = setup.entry.variant.callers := exit_.2.2.2.2.2.1
  have results : u.frame.results = t.frame.results := by
    rw [exit_.2.2.2.2.1,exit_.2.2.2.1.1]
    exact setup.entry.entries.variantReady.2.1.trans
      (sameResults.trans setup.entry.entries.frozenReady.2.1.symm)
  obtain ⟨resumedV,returnedV,reads,_,_,_⟩ := returnValues_related results
    (scopeF.trans setup.frozen.callers) (scopeV.trans setup.variant.callers) destinations
    shape distinctF distinctV (caller_reads_of_exit setup aligned shape exit_) returnedF
  have source := setup.frozen.resumed scopeF returnedF
  have target := setup.variant.resumed scopeV returnedV
  obtain ⟨count,reached⟩ := paired.reached
  obtain ⟨effectF,effectV⟩ := effects vs t u n k frozen variant exit_ resumedF resumedV returnedF returnedV
  have memory : PublicEqual (Public i.af) resumedF resumedV := by
    rw [← sameFrozenInput]
    exact return_publicEqual exit_.1 returnedF returnedV
  exact ⟨resumedV,returnedV,
    ⟨⟨tail,nonempty,source.2.1.trans restF,target.2.1.trans restV,supported⟩,
      ⟨count+(n+2),reached.trans (call_steps setup.frozen frozen returnedF)⟩,
      reads,memory,
      effect_trans _ _ paired.frozenEffect effectF,effect_trans _ _ paired.variantEffect effectV⟩⟩

#print axioms sync_call_continuation
#print axioms sync_resume_of_exit
end S4Shape.Callee
