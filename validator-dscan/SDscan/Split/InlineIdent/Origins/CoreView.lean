import SDscan.Split.InlineIdent.Origins.Records

/-! [inferred] Abstract stores change home facts but leave the control core untouched.
-- @ref LLP 0002.003#34-producers — isolate the memory component of transfer.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def originCoreView (facts : OriginState) := (facts.gp,facts.compare,facts.truth,facts.aliases)

theorem origin_core_view_sound (a : EntryInput) (host : Addr) (source target : OriginState) (s : Arm64.State)
    (equal : originCoreView source = originCoreView target) (holds : OriginCoreHolds a host source s) :
    OriginCoreHolds a host target s := by
  have gp : source.gp = target.gp := congrArg (fun view => view.1) equal
  have comparison : source.compare = target.compare := congrArg (fun view => view.2.1) equal
  have truth : source.truth = target.truth := congrArg (fun view => view.2.2.1) equal
  have aliases : source.aliases = target.aliases := congrArg (fun view => view.2.2.2) equal
  rcases holds with ⟨⟨size,registers⟩,snapshots,predicates,groups⟩
  refine ⟨⟨by rw [←gp]; exact size,?_⟩,?_,?_,?_⟩
  · intro r; rw [←gp]; exact registers r
  · intro item found; exact snapshots item (comparison.symm ▸ found)
  · intro r cond found; exact predicates r cond (truth.symm ▸ found)
  · intro group member; exact groups group (aliases.symm ▸ member)

theorem origin_store_core_view (index : Nat) (facts : OriginState) (size : Arm64.Size) (rt rn : Reg) (mode : Address) :
    originCoreView (originTransfer index (.memory false size rt rn mode) facts) =
      originCoreView (originDefault facts (.memory false size rt rn mode)) := by
  cases size <;> cases mode
  all_goals by_cases base : rn = 6
  all_goals try subst rn
  all_goals simp only [originTransfer,originCoreView,originWriteHome]
  all_goals repeat' (first | rfl | (simp_all; done) | split)

#print axioms origin_store_core_view
end SDscan.Split.InlineIdent
