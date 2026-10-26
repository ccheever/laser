import S4Shape.Callee.PrepObstruction
import Validator.Showcase.LexerCore.RootIndentScan.ScanPrepare
import Validator.Showcase.LexerCore.RootInit.EntryFacts

/-!
[observed] S3's prepared root-to-scan call accepts any coherent root labels.
Relabeling the private root preserves preparation metadata; root/cell
coincidence is no longer a nested entry requirement.
-- @ref LLP 0002.003#118-s4-the-route — retain actual preparation in the root/cell interface counterexample.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit.IndentScan

/-- The frozen raw root entry really has the coincidence used by the
obstruction. It remains true at every unchanged root frame prefix. -/
theorem frozen_root_state_coincides (pre : RootPre a before)
    (frame : c.frame = before.frame) (bundle : StateBundle c "s@5117" slots) : slots.ntok = slots.root := by
  obtain ⟨_,m,contract,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have first : c.frame.binding "s@5117.ntok" = .ok
      ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ :=
    bundle.2.1 ("s@5117.ntok",⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩)
      (by simp [LexState.names,stateBindings])
  rw [frame,canonical] at first
  have allocated : ∃ b, (RootSplit.Init.config a m).frame.binding "s@5117.ntok" = .ok b ∧ b.cell = b.root :=
    ⟨_,rfl,rfl⟩
  obtain ⟨b,lookup,coincides⟩ := allocated
  have same := Except.ok.inj (lookup.symm.trans first)
  rw [same] at coincides
  exact coincides

theorem live_relabelRoots (live : LiveFrame fn c) (ρ : Nat → Nat)
    (injective : Function.Injective ρ)
    (bounded : ∀ root, root < c.state.nextCell → ρ root < c.state.nextCell) :
    LiveFrame fn (relabelRoots ρ c) := by
  refine ⟨live.function,live.results,?_,?_,?_,?_,live.fresh,live.callers⟩
  · simpa only [relabelRoots,relabelFrameRoots,List.map_map,Function.comp_def,
      relabelBindingRoots] using live.shape
  · simpa only [Hoare.CoreRules.CellDistinct,relabelRoots,relabelFrameRoots,List.map_map,Function.comp_def,
      relabelBindingRoots] using live.distinct
  · intro b member
    obtain ⟨old,oldMember,rfl⟩ := List.mem_map.mp member
    exact ⟨(live.bounds old oldMember).1,bounded _ (live.bounds old oldMember).2⟩
  · intro b member e other
    obtain ⟨oldB,memberB,rfl⟩ := List.mem_map.mp member
    obtain ⟨oldE,memberE,rfl⟩ := List.mem_map.mp other
    exact (Function.Injective.eq_iff injective).trans (live.roots oldB memberB oldE memberE)

theorem scan_prepare_program (lookup : q.function "scan_line" = .ok LaserFragment.fn_934) :
    prepareCall q c dst "scan_line" args = prepareCall lexerS3 c dst "scan_line" args := by
  simp only [prepareCall,lookup,scan_lookup]

-- The old root_scan_preparation_obstruction is retired: independent scalar
-- ownership and AliasEqual no longer force the first field to equal its root.
#print axioms frozen_root_state_coincides
#print axioms live_relabelRoots
#print axioms scan_prepare_program
end S4Shape.Callee
