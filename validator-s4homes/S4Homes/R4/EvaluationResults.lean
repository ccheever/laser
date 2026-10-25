import S4Homes.R4.ResultStore
import Validator.Lower.FragmentV1.Simulation.Boundary.EvaluationResults

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/EvaluationResults.lean`; S3 source stays unchanged.
[inferred] EvaluationFrame protects every result slot: checked allocation
keeps those slots disjoint from all recursive expression temporaries.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — earlier return values survive later expression evaluation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
open Simulation.Boundary
set_option Elab.async false

theorem evaluation_result_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (ctx : Certificate.Context)
    (context : ContextAt p image ir ctx) (s t : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (frame : EvaluationFrame a ctx 0 s t)
    (j off : Nat) (hi : ctx.frame.results[j]? = some off) :
    BytesAgree s t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)) := by
  obtain ⟨pc,relation⟩ := data
  have laws := h.allocation.2.2.1 ctx.frame context.2.2.2.2.1
  have noWrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := relation.artifactEntry.frameNoWrap
  have hwrap : a.frames.toNat+ctx.frame.offset+ctx.frame.bytes ≤ 2^64 := by
    have := laws.2.2.2.1
    omega
  intro n hn
  apply frame
  intro k hk hk' m hm
  exact ownedSlots_separate ctx.frame a.frames hwrap
    (fun off hm => (laws.2.2.2.2.2.1 off hm).2) laws.2.2.2.2.2.2.1
    (.result j,off) (.temporary k,ctx.frame.temporaries[k]!)
    (result_owned ctx.frame j off hi) (temporary_owned ctx.frame k hk') (by simp) n hn m hm

#print axioms evaluation_result_frame
end Validator.Lower.FragmentV1.S4Homes.R4
