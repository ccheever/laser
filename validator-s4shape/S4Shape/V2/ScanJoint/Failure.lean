import S4Shape.V2.ScanJoint.Relation

-- @ref LLP 0002.003#118-s4-the-route — derive all three route facts at an actual shared early-return site from the joint checkpoint.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Sync)

theorem finish_at_site (sync : Sync o f v current cursor) (site : ScanValues.ReturnSite)
    (todoF : f.todo = .stmt (ScanValues.subtree LaserFragment.fn_934.body site.path.toList) :: restF)
    (todoV : v.todo = .stmt (ScanValues.subtree shapeScan.body site.path.toList) :: restV) : Finished o f v := by
  have returnedF : ScanProgress.Returned f := by
    rw [ScanValues.frozen_return_site] at todoF
    exact ⟨[.lit (u32 site.code)],restF,[u32 site.code],todoF,rfl⟩
  have returnedV : ScanProgress.Returned v := by
    rw [ScanValues.literal_return_site] at todoV
    exact ⟨[.lit (u32 site.code)],restV,[u32 site.code],todoV,rfl⟩
  have bytes : ByteEffect (scanWritesFor o.af o.frozen) o.variant.state v.state := by
    have effect := sync.variantEffect
    rw [← ScanMemory.scan_writes_eq o.ready o.inputs] at effect
    obtain ⟨_,_,_,_,outside,initialized,_,_,logged⟩ := effect
    exact ⟨outside,initialized,logged⟩
  exact ⟨⟨⟨site,⟨restF,todoF⟩,⟨restV,todoV⟩⟩,
    (fun name member => sync.formals name (ScanValues.Replay.mutable_is_formal name member))⟩,
    ⟨returnedF,returnedV,sync.memory,bytes,sync.variantEffect.2.2.2.2.2.2.2.1⟩,
    ScanMemory.CellEffect.of_effect sync.variantEffect⟩

#print axioms finish_at_site
end S4Shape.V2.ScanJoint
