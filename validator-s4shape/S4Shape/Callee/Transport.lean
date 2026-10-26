import S4Shape.Callee.Prefix

-- @ref LLP 0002.003#118-s4-the-route — reuse closed leaf rows under a different surrounding program, with fetched-callee agreement made explicit.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

/-- A scope-confinement sub-row for the chosen function. The final Effect
retains its entry frame/callers, so a later return from a different invocation
does not qualify. This remains a hypothesis until proved for the leaf. -/
def ConfinedCalls (p q : Program) (fn : Function) : Prop :=
  ∀ c vs t n (footprint : Addr → Prop) mutable,
    FrameReady fn c → Segment p fn.body c .returned vs t n →
    Effect fn c t footprint mutable →
    V2.ScanValues.CallsAgreeThrough p q n {c with todo := .stmt fn.body :: c.todo}

theorem refines_change_program (p q : Program) (fn vn : Function)
    (P : EntryInput → Config → Prop) (writes : EntryInput → Config → Addr → Prop)
    (mutable : List Name) (pInterface : SameInterface p) (qInterface : SameInterface q)
    (refines : FunctionRefines p fn vn P writes mutable)
    (calls : ConfinedCalls p q vn) : FunctionRefines q fn vn P writes mutable := by
  intro af av c d pre entries same contract pools
  have contractP : InputContract p av d.state.mem := by
    rw [pInterface.contract,← qInterface.contract]
    exact contract
  have poolsP : PoolsReady p av d := by
    simpa only [PoolsReady,pInterface.constants,← qInterface.constants] using pools
  obtain ⟨vs,t,u,n,k,frozen,variant,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines af av c d pre entries same contractP poolsP
  have agreement := calls d vs u k (writes af c) mutable entries.variantReady variant exit_.2.2.2.2
  have layouts : p.layouts = q.layouts := pInterface.layouts.trans qInterface.layouts.symm
  have regions : entryRegions p av = entryRegions q av :=
    (pInterface.regions av).trans (qInterface.regions av).symm
  exact ⟨vs,t,u,n,k,frozen,
    V2.ScanValues.segment_program_transport p q layouts variant agreement,safeF,
    V2.ScanValues.path_safe_transport p q layouts regions variant.path agreement safeV,
    immutableF,by simpa only [ImmutablePreserved,regions] using immutableV,exit_⟩

theorem refines_weaken_pre (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (refines : FunctionRefines q fn vn P writes mutable)
    (pre : ∀ a c, Q a c → P a c) : FunctionRefines q fn vn Q writes mutable := by
  intro af av c d admitted entries same contract pools
  exact refines af av c d (pre af c admitted) entries same contract pools

#print axioms refines_change_program
#print axioms refines_weaken_pre
end S4Shape.Callee
