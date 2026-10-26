import S4Shape.V2.Prep.VendorSyntax
import S4Shape.V2.Prep.AtSource
import S4Shape.V2.Prep.IdentEntry
import S4Shape.V2.Prep.SiteData

/-!
[inferred] Both at sites close from the original frozen summary. Only the
source-only bounded identifier arguments remain in the vendor assembly.
-- @ref LLP 0002.003#118-s4-the-route — replace vendor's prepared-entry row by its precise frozen identifier admission facts.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

/-- Source reachability and original VendorPre only; no target configuration,
prepared entry, callee execution, continuation policy or budget appears. -/
def VendorIdentSource : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count,
    VendorPre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo} c →
    c.frame = entry.frame →
    ∀ site rest, c.todo = .stmt (.call ["$callResult219"] "ident_end"
      [.buffer "b",.value (.local "$callArgument217"),.value (.local "$callArgument218")] site) :: rest →
    ∃ start limit, start ≤ limit ∧ limit ≤ a.n ∧
      c.frame.read c.state "$callArgument217" = .ok (u64 start) ∧
      c.frame.read c.state "$callArgument218" = .ok (u64 limit)

theorem vendor_at_site_data (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre)
    (paired : Sync (fun _ _ _ => False) [] i c d)
    (arg dst : Name) (declared : LaserFragment.fn_949.locals.find? (·.name == dst) =
      some ⟨dst,.int .w8 .unsigned .machine,dst⟩)
    (destinationPrivate : dst ≠ "start@3890" ∧ dst ≠ "limit@3903")
    (pending : c.todo = .stmt (.call [dst] "at" [.buffer "b",.value (.local arg)] site) :: rest) :
    PreparedSiteData i atRow (fun _ _ _ => False) [] c d := by
  obtain ⟨_,tail,nonempty,restEq⟩ := vendor_call_syntax i paired pending
  obtain ⟨entered,prepared⟩ := frozen_call_prepared_of_sync i paired (vendor_oldActivation i.entries.frozenReady) vendor_frozen pending
  obtain ⟨index,read⟩ := at_argument_of_prepared prepared
  have live := (sync_live_frames i paired).1
  obtain ⟨bd,destination,decl⟩ := Hoare.binding_of_decl live.shape declared
  apply scalar_site_data i paired atRow (by rfl) lookup (by rfl) (by rfl) rfl
    (by intros; exact id) pending tail nonempty restEq
  · intro formal member readonly
    change formal ∈ ["start@3890","limit@3903"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · simpa using destinationPrivate.1.symm
    · simpa using destinationPrivate.2.symm
  · exact at_prepared_pair_of_sync interface lookup i paired (sync_vendor_source i paired) (by decide) (by decide)
      (fun _ impossible => impossible.elim) arg dst index bd read destination (congrArg Local.ty decl) pending

theorem vendor_prepared_rows_of_ident_source
    (interface : SameInterface q) (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (identLookup : q.function "ident_end" = .ok V2.shapeIdent) (admission : VendorIdentSource) :
    PreparedSiteRows q LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []
      Bool (vendorCallees V2.shapeIdent) (fun _ => True) := by
  intro i c d paired call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  obtain ⟨allowed,tail,nonempty,restEq⟩ := vendor_call_syntax i paired pending
  rcases vendor_call_cases allowed with ⟨rfl,rfl,rfl⟩ | ⟨rfl,rfl,rfl⟩ | ⟨rfl,rfl,rfl⟩
  · exact ⟨false,trivial,vendor_at_site_data interface atLookup i paired _ _ rfl ⟨by decide,by decide⟩ pending⟩
  · exact ⟨false,trivial,vendor_at_site_data interface atLookup i paired _ _ rfl ⟨by decide,by decide⟩ pending⟩
  · obtain ⟨count,reached⟩ := paired.reached
    obtain ⟨start,limit,lower,upper,read0,read1⟩ := admission i.af i.frozen c count i.pre reached paired.frozenEffect.1 site rest pending
    have live := (sync_live_frames i paired).1
    obtain ⟨bd,destination,decl⟩ := Hoare.binding_of_decl live.shape
      (show LaserFragment.fn_949.locals.find? (·.name == "$callResult219") =
        some ⟨"$callResult219",.int .w64 .unsigned .size,"$callResult219"⟩ from rfl)
    refine ⟨true,trivial,?_⟩
    apply scalar_site_data i paired (identRow V2.shapeIdent) (by rfl) identLookup (by rfl) (by rfl) rfl
      (by intros; exact id) pending tail nonempty restEq
    · intro formal member _
      change formal ∈ ["start@3890","limit@3903"] at member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> decide
    · exact ident_prepared_pair_of_sync interface identLookup i paired (sync_vendor_source i paired) (by decide) (by decide)
        (fun _ impossible => impossible.elim) _ _ _ start limit lower upper bd read0 read1 destination (congrArg Local.ty decl) pending

theorem vendor_call_sites_of_ident_source
    (interface : SameInterface q) (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (identLookup : q.function "ident_end" = .ok V2.shapeIdent) (admission : VendorIdentSource) :
    CallSites q vendorRow (Sync (fun _ _ _ => False) []) Bool (vendorCallees V2.shapeIdent) (fun _ => True) :=
  vendor_call_sites_of_prep_rows (vendor_prepared_rows_of_ident_source interface atLookup identLookup admission)

#print axioms vendor_call_sites_of_ident_source
#print axioms vendor_at_site_data
end S4Shape.Callee
