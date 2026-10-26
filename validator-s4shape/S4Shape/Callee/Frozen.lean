import S4Shape.Callee.Assembly
import S4Shape.V2.ScanMemory.Frozen
import Validator.Showcase.LexerCore.Helpers

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — obtain actual frozen executions and footprints from the proved S3 summaries.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem vendor_frozen : FrozenReturns LaserFragment.fn_949 VendorPre
    (fun _ _ _ => False) [] := by
  intro a c pre
  obtain ⟨start,limit,entry,source,lower,upper,inputs⟩ := pre
  have summary := (helper_summaries a).vendor_end c start limit LaserFragment.fn_949 (by rfl)
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    summary c ⟨entry.2.1,entry,source,lower,upper,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨⟨vs,t,n,segment,safe,immutable,post.2⟩⟩

theorem scan_frozen : FrozenReturns LaserFragment.fn_934 ScanPre scanWritesFor scanMutable := by
  intro a c pre
  obtain ⟨run⟩ := V2.ScanMemory.frozen_run pre
  exact ⟨⟨run.values,run.exit,run.fuel,run.segment,run.safe,run.immutable,run.effect⟩⟩

#print axioms vendor_frozen
#print axioms scan_frozen
end S4Shape.Callee
