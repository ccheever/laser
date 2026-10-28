/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedResumeReload.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.LinearUpgrade
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.ReturnResume.Complete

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

theorem encoded_reload_resume_data (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) (ctx : S4Homes.Context)
    (context : S4Homes.Recipe.CallRows.ContextAt p image (resumed ir caller rest) ctx)
    (smallCode : 4*(registerCode ctx.frame true ctx.frame.homes).length < 2^64)
    (located : Word.Located image (registerCode ctx.frame true ctx.frame.homes) s) :
    ∃ t, t = Word.execute (registerCode ctx.frame true ctx.frame.homes) s ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧
      R3.DataRel p image a (resumed ir caller rest) t ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized  := by
  obtain ⟨target,same,segment,dataNext,memory,initialized⟩ := S4Homes.Recipe.CallRows.ReturnResume.encoded_reload_resume_data
    p candidate image static a ir s data caller rest callers ctx context located
  subst target
  exact ⟨_,rfl,LinearUpgrade.segment _ segment smallImage smallCode (registerCode_linear _ _ _) located scopeFrame codeBase
    (EntryScope.free_path scopeFrame codeBase _ s
      (FreeRecipes.register_code p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 true ctx.frame.homes (fun _ member => member))),
    dataNext,memory,initialized⟩

#print axioms encoded_reload_resume_data
end SClean.Split.Values.Source.ScopedResume
