/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedResumeRoute.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.ReturnResume.JumpRoute

/-!
[inferred] Strengthen caller resumption with private-home scope while reusing
its exact endpoint, full relation and suspended-register initialization proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain public scope through actual caller reloads and result assignments.
-/
namespace SClean.Split.Values.Source.ScopedResume
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.ReturnResume
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem route_run (scopeFrame codeBase : Addr) {image : Image} {start finish : Nat} (route : JumpRoute image start finish)
    (p : Program) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ R3.DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish := by
  induction route generalizing s with
  | refl => exact ⟨s, PublicSegments.refl image scopeFrame codeBase s, data, pc⟩
  | @step start middle finish branch tail ih =>
    let off := BitVec.ofInt 64 (Int.ofNat middle - Int.ofNat start)
    let next := Word.execute [.branch false off] s
    obtain ⟨ghost, related⟩ := data
    have snapshot : s.entry.input = a := related.snapshot.1
    have aligned : start % 4 = 0 := branch.1
    have located : Word.Located image [.branch false off] s := by
      refine ⟨⟨start/4, (List.getElem?_eq_some_iff.mp branch.2).1, branch.2, ?_⟩, trivial⟩
      rw [snapshot, show 4*(start/4) = start by omega]
      exact pc
    have segment : PublicSegments.Segment image scopeFrame codeBase s next := ⟨_, rfl, located, Word.safe_of_no_access _ s (by
      intro instruction member state
      have same := List.mem_singleton.mp member
      subst instruction
      rfl),EntryScope.free_path scopeFrame codeBase _ s rfl⟩
    have initialized : next.initialized = s.initialized := execute_no_stores _ _ (by
      intro instruction member state
      have same := List.mem_singleton.mp member
      subst instruction
      rfl)
    have nextData : R3.DataRel p image a ir next :=
      R3.dataRel_readOnly p image a ir (withPC s ghost) next related rfl initialized rfl
        (fun _ _ _ _ _ _ => rfl) rfl rfl ⟨rfl, rfl, fun _ _ _ => rfl⟩
    have nextPC : next.machine.pc = a.imageBase + BitVec.ofNat 64 middle := by
      change s.machine.pc + off = _
      rw [pc]
      exact relative_jump_address _ _ _
    obtain ⟨t, remaining, finalData, finalPC⟩ := ih next nextData nextPC
    exact ⟨t, PublicSegments.trans segment remaining, finalData, finalPC⟩

#print axioms route_run
end SClean.Split.Values.Source.ScopedResume
