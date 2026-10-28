/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedResumeCopy.lean`. Existing package files remain unchanged. -/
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

theorem copy_result_write (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (homes : HomeLaws) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (callee : FunctionFrame) (calleeMember : callee ∈ image.allocation.frames)
    (name : Name) (home : Home) (lookup : S4Homes.contextHome ctx name = .ok home)
    (offset : Nat) (resultMember : offset ∈ callee.results) (value : Value) (state : Showcase.FragmentV1.State)
    (written : ir.frame.write ir.state name value = .ok state)
    (resultInit : SlotInitialized s (a.frames + BitVec.ofNat 64 (callee.offset + offset)))
    (resultValue : s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = valueBits value)
    (located : Word.Located image (S4Homes.Recipe.CallRows.ReturnResume.copyResult (callee.offset + offset) ctx.frame home) s) :
    ∃ t, t = Word.execute (S4Homes.Recipe.CallRows.ReturnResume.copyResult (callee.offset + offset) ctx.frame home) s ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧
      R3.DataRel p image a {ir with state} t ∧
      ∀ other ∈ callee.results, SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + other))  := by
  obtain ⟨target,same,segment,dataNext,slots⟩ := S4Homes.Recipe.CallRows.ReturnResume.copy_result_write p candidate image static homes
    a ir s data ctx context callee calleeMember name home lookup offset resultMember value state written resultInit resultValue located
  subst target
  have homeMember := (S4Homes.Recipe.CallRows.ReturnResume.contextHome_member p image ir ctx context name home lookup).1
  have homeSlot : home.offset ∈ ctx.frame.slots := by simp [FunctionFrame.slots,List.mem_map.mpr ⟨home,homeMember,rfl⟩]
  have resultSlot : offset ∈ callee.slots := by simp [FunctionFrame.slots,List.mem_append,resultMember,or_true,true_or]
  have homeBounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 home.offset homeSlot
  have resultBounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame callee calleeMember offset resultSlot
  have length : 4*(S4Homes.Recipe.CallRows.ReturnResume.copyResult (callee.offset+offset) ctx.frame home).length < 2^64 := by
    rw [S4Homes.Recipe.CallRows.ReturnResume.copyResult,List.length_append,FreeRecipes.frame_length true 0 _ resultBounds.1 resultBounds.2]
    have := FreeRecipes.write_home_length ctx.frame home homeBounds.1 homeBounds.2
    omega
  have free : (S4Homes.Recipe.CallRows.ReturnResume.copyResult (callee.offset+offset) ctx.frame home).all EntryScope.free = true := by
    rw [S4Homes.Recipe.CallRows.ReturnResume.copyResult,List.all_append,FreeRecipes.frame true 0 _ resultBounds.1 resultBounds.2,
      FreeRecipes.write_home ctx.frame home homeBounds.1 homeBounds.2]
    rfl
  exact ⟨_,rfl,LinearUpgrade.segment _ segment smallImage length (copyResult_linear _ _ _) located scopeFrame codeBase
    (EntryScope.free_path scopeFrame codeBase _ s free),dataNext,slots⟩

#print axioms copy_result_write
end SClean.Split.Values.Source.ScopedResume
