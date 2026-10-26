import S4Shape.Callee.PrepStorage

/-!
[inferred] A smaller assembly than assuming CallSites: local preparation and
footprint facts suffice. The call-cut budget and checked source/target returns
are derived, as are resumed reads, memory, reachability and accumulated Effects.
Prepared entries and finite site policies remain explicit in this assembly;
root identities and scalar ownership are independent in the shared EntryPair.
-- @ref LLP 0002.003#118-s4-the-route — expose prepared-entry sub-rows while closing call-cut and resumed-state assembly.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem resumeAligned_of_prepared_policy
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (setup : PreparedPair q fn vn Q c d)
    (sameF : setup.entry.af = i.af) (aligned : CallerCellsAligned setup)
    (sameResults : vn.results = fn.results)
    (tail : List Task) (nonempty : tail ≠ [])
    (restF : setup.frozen.rest = tail ++ i.frozen.todo)
    (restV : setup.variant.rest = tail ++ i.variant.todo)
    (calleeWrites : EntryInput → Config → Addr → Prop) (calleeMutable : List Name)
    (policyF : ReadonlyPolicy setup.frozen caller mutable calleeMutable)
    (policyV : ReadonlyPolicy setup.variant caller mutable calleeMutable)
    (contained : ∀ addr, calleeWrites setup.entry.af setup.entry.frozen addr → writes i.af i.frozen addr)
    (path : Steps lexerS3 budget c final) (stopped : LocalStop i final) :
    ResumeAligned setup calleeWrites calleeMutable (Sync writes mutable i) budget := by
  obtain ⟨tail',restF',_,supported,destinations⟩ := sync_call_continuation i paired setup
  have sameTail : tail = tail' := List.append_cancel_right (restF.symm.trans restF')
  subst tail'
  have effects := callEffectLift_of_sync i paired setup calleeWrites calleeMutable policyF policyV contained
  intro vs t u n k frozen variant exit_
  obtain ⟨resumedF,returnedF⟩ := frozen_return_of_localStop i paired old setup path stopped frozen
  obtain ⟨resumedV,returnedV,related⟩ := sync_resume_of_exit i paired setup sameResults aligned sameF
    tail nonempty supported restF restV destinations calleeWrites calleeMutable
    effects frozen variant exit_ returnedF
  exact ⟨resumedF,resumedV,returnedF,returnedV,related,
    call_bound_of_localStop i paired old setup path stopped frozen⟩

def PreparedSiteRows (q : Program) (caller : Function)
    (P : EntryInput → Config → Prop) (writes : EntryInput → Config → Addr → Prop)
    (mutable : List Name) (ι : Type) (family : ι → Row) (allowed : ι → Prop) : Prop :=
  ∀ (i : Invocation q caller caller P) c d, Sync writes mutable i c d → CallHead c →
    ∃ key, allowed key ∧
      ∃ setup : PreparedPair q (family key).frozen (family key).variant (family key).pre c d,
        setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
        (family key).variant.results = (family key).frozen.results ∧
        ∃ tail, tail ≠ [] ∧ setup.frozen.rest = tail ++ i.frozen.todo ∧
          setup.variant.rest = tail ++ i.variant.todo ∧
          ReadonlyPolicy setup.frozen caller mutable (family key).mutable ∧
          ReadonlyPolicy setup.variant caller mutable (family key).mutable ∧
          (∀ addr, (family key).writes setup.entry.af setup.entry.frozen addr → writes i.af i.frozen addr)

theorem call_sites_of_family_of_prep_rows
    (q : Program) (caller : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (old : ∀ i : Invocation q caller caller P,
      OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (rows : PreparedSiteRows q caller P writes mutable ι family allowed) :
    CallSites q ⟨caller,caller,P,writes,mutable⟩ (Sync writes mutable) ι family allowed := by
  intro i budget c d final paired call positive path stopped
  obtain ⟨key,permitted,setup,sameF,sameV,aligned,results,tail,nonempty,restF,restV,policyF,policyV,contained⟩ :=
    rows i c d paired call
  exact ⟨key,permitted,setup,sameV,resumeAligned_of_prepared_policy i paired (old i) setup sameF aligned
    results tail nonempty restF restV (family key).writes (family key).mutable policyF policyV contained path stopped⟩

theorem vendor_call_sites_of_prep_rows
    (rows : PreparedSiteRows q LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []
      Bool (vendorCallees ident) (fun _ => True)) :
    CallSites q vendorRow (Sync (fun _ _ _ => False) []) Bool
      (vendorCallees ident) (fun _ => True) :=
  call_sites_of_family_of_prep_rows q _ _ _ _ (fun i => vendor_oldActivation i.entries.frozenReady)
    Bool (vendorCallees ident) (fun _ => True) rows

theorem scan_call_sites_of_prep_rows
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (rows : PreparedSiteRows q LaserFragment.fn_934 ScanPre scanWritesFor scanMutable ι family allowed) :
    CallSites q ⟨LaserFragment.fn_934,LaserFragment.fn_934,ScanPre,scanWritesFor,scanMutable⟩
      (Sync scanWritesFor scanMutable) ι family allowed :=
  call_sites_of_family_of_prep_rows q _ _ _ _ (fun i => scan_oldActivation i.entries.frozenReady)
    ι family allowed rows

theorem root_call_sites_of_prep_rows
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (rows : PreparedSiteRows q LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] ι family allowed) :
    CallSites q ⟨LaserFragment.fn_935,LaserFragment.fn_935,RootPre,(fun a _ => rootWrites a),[]⟩
      (Sync (fun a _ => rootWrites a) []) ι family allowed :=
  call_sites_of_family_of_prep_rows q _ _ _ _ (fun i => root_oldActivation i.entries.frozenReady)
    ι family allowed rows

theorem unchanged_refines_of_prep_rows
    (q : Program) (caller : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (frozen : FrozenReturns caller P writes mutable) (support : BodySupported caller)
    (internal : ∀ i : Invocation q caller caller P,
      InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i))
    (old : ∀ i : Invocation q caller caller P,
      OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (rows : PreparedSiteRows q caller P writes mutable ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) :
    FunctionRefines q caller caller P writes mutable :=
  unchanged_refines_of_sync q caller P writes mutable frozen support internal ι family allowed
    (call_sites_of_family_of_prep_rows q caller P writes mutable old ι family allowed rows) callees

#print axioms call_sites_of_family_of_prep_rows
#print axioms resumeAligned_of_prepared_policy
#print axioms vendor_call_sites_of_prep_rows
#print axioms scan_call_sites_of_prep_rows
#print axioms root_call_sites_of_prep_rows
#print axioms unchanged_refines_of_prep_rows
end S4Shape.Callee
