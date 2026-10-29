/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataHome.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.LinearUpgrade
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.Data.Home

/-!
[inferred] Reuse the full existing first-write proof and recover the safety
of its exact linear recipe. Syntactic private scope supplies the stronger path.
-- @ref LLP 0002.003#34-producers — strengthen home writes without repeating memory and alias semantics.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem write_home (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (homes : S4Homes.HomeLaws)
    (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64)
    (a : EntryInput) (ir : Config) (source : FragmentV1Machine.State)
    (data : S4Homes.R3.DataRel p image a ir source) (ctx : S4Homes.Context)
    (context : S4Homes.Recipe.ContextAt S4Homes.atomicWide p image ir ctx)
    (name : Name) (home : Home) (selected : S4Homes.contextHome ctx name = .ok home)
    (value : Value) (state : Showcase.FragmentV1.State) (written : ir.frame.write ir.state name value = .ok state)
    (valueAt : source.machine.x 0 = valueBits value)
    (located : Word.Located image (S4Homes.R3.writeHomeCode ctx.frame home) source) :
    PublicSegments.Segment image frame codeBase source (Word.execute (S4Homes.R3.writeHomeCode ctx.frame home) source) ∧
      S4Homes.R3.DataRel p image a {ir with state} (Word.execute (S4Homes.R3.writeHomeCode ctx.frame home) source) := by
  have old := S4Homes.Recipe.Data.writeHome_correct p candidate image static homes a ir source data ctx context
    name home selected value state written valueAt located
  obtain ⟨member,_name⟩ := S4Homes.Recipe.Data.contextHome_member p image ir ctx context name home selected
  have slot : home.offset ∈ ctx.frame.slots := by
    simp [FunctionFrame.slots,List.mem_map.mpr ⟨home,member,rfl⟩]
  have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 home.offset slot
  have count := FreeRecipes.write_home_length ctx.frame home bounds.1 bounds.2
  exact ⟨LinearUpgrade.segment _ old.1 smallImage (by omega) (S4Homes.R3.Data.writeHome_linear _ _) located frame codeBase
    (EntryScope.free_path frame codeBase _ source (FreeRecipes.write_home ctx.frame home bounds.1 bounds.2)),old.2⟩

#print axioms write_home
end SClean.Split.Values.Source.ScopedData
