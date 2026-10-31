import SDscan.Split.HelperIdent.CallerAtPrepare
import SDscan.Split.HelperIdent.CallerAtReload
import SDscan.Split.HelperIdent.CallerLetterBound
import SDscan.Split.HelperIdent.Bridge

/-! [inferred] The real nonzero vendor prefix saves its context, calls
byte-at, restores the cursor components, and follows one matching letter path.
Accepted paths carry the derived pre-EOF cursor bound into the helper caller.
-- @ref LLP 0002.003#34-producers — discharge the caller's numeric and liveness entry context.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
open SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure CallerHeadResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) (accept : Bool) : Prop where
  bridge : Bridge run code source target left right rest
  paired : GateMeta run (Word.execute left source) (Word.execute right target)
  roots : RootsEqual run.a (Word.execute left source) (Word.execute right target)
  sourcePC : (Word.execute left source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(if accept then 2199 else 2195))
  targetPC : (Word.execute right target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(if accept then 2199 else 2195))
  cursorBound : accept = true → ((Word.execute left source).machine.x 9+(Word.execute left source).machine.x 11).toNat < run.a.n
  positive : 0 < left.length

 theorem caller_head (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (pair : Pair run 2127 source target) (tail : Tail run code source) (nonzero : source.machine.x 11 ≠ 0) :
    ∃ left right rest accept, CallerHeadResult run code source target left right rest accept := by
  obtain ⟨rest1,front⟩ := caller_front run code source target pair tail nonzero
  let fs := Word.execute callerFront source
  let ft := Word.execute callerFront target
  obtain ⟨rest2,copies⟩ := caller_at_prepare run rest1 fs ft front.paired front.sourceTail front.roots front.scratch front.sourcePC front.targetPC
  let cs := Word.execute (callerAtCopies.map Copy.instruction) fs
  let ct := Word.execute (callerAtCopies.map Copy.instruction) ft
  have cspc : cs.machine.pc = run.a.imageBase+(8636#64) := by rw [at_copies_pc fs,front.sourcePC]; bv_omega
  have ctpc : ct.machine.pc = run.a.imageBase+(8636#64) := by rw [at_copies_pc ft,front.targetPC]; bv_omega
  obtain ⟨rest3,called⟩ := caller_at_invoke run rest2 cs ct copies.paired copies.sourceTail cspc ctpc (at_copy_cells run fs ft front.paired copies.values)
  let ds := Word.execute (callerAtCode cs) cs
  let dt := Word.execute (callerAtCode ct) ct
  have cell : CellPair run.a 2288 ds dt := by
    simpa only [ds,dt,callerAtCode,Word.execute_append,word_singleton,atFinal,callerAtEntry] using called.summary.cell
  obtain ⟨rest4,reload⟩ := caller_at_reload run rest3 ds dt called.paired called.sourceTail cell called.sourcePC called.targetPC
  let ts := Word.execute (callerAtReloads.map Copy.instruction) ds
  let tt := Word.execute (callerAtReloads.map Copy.instruction) dt
  have tspc : ts.machine.pc = run.a.imageBase+(8712#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ _ (caller_blocks_checked callerAtReloads (by simp [callerBlocks])).2.2.2,called.sourcePC,show (callerAtReloads.map Copy.instruction).length = 18 from by decide +kernel]
    bv_omega
  have ttpc : tt.machine.pc = run.a.imageBase+(8712#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ _ (caller_blocks_checked callerAtReloads (by simp [callerBlocks])).2.2.2,called.targetPC,show (callerAtReloads.map Copy.instruction).length = 18 from by decide +kernel]
    bv_omega
  have value : ts.machine.x 3 = tt.machine.x 3 :=
    (SPromote.WordView.register 3238 run.a.frames _ 3).symm.trans
      ((reload.values 3 (by simp [atReloadOutputs])).trans (SPromote.WordView.register 3238 run.a.frames _ 3))
  obtain ⟨rest5,alpha⟩ := caller_alpha run rest4 ts tt reload.paired reload.sourceTail (at_reload_roots run _ _ _ _ reload) value tspc ttpc
  let alphaCode := callerAlphaCode ts.machine
  have b1 : Bridge run code source target callerFront callerFront rest1 :=
    ⟨front.split,front.sourceTail,front.sourceLocated,front.targetLocated,front.targetSafe⟩
  have b2 : Bridge run rest1 fs ft (callerAtCopies.map Copy.instruction) (callerAtCopies.map Copy.instruction) rest2 :=
    ⟨copies.split,copies.sourceTail,copies.sourceLocated,copies.targetLocated,copies.targetSafe⟩
  have b3 : Bridge run rest2 cs ct (callerAtCode cs) (callerAtCode ct) rest3 :=
    ⟨called.split,called.sourceTail,called.sourceLocated,called.targetLocated,called.targetSafe⟩
  have b4 : Bridge run rest3 ds dt (callerAtReloads.map Copy.instruction) (callerAtReloads.map Copy.instruction) rest4 :=
    ⟨reload.split,reload.sourceTail,reload.sourceLocated,reload.targetLocated,reload.targetSafe⟩
  have b5 : Bridge run rest4 ts tt alphaCode alphaCode rest5 :=
    ⟨alpha.split,alpha.sourceTail,alpha.sourceLocated,alpha.targetLocated,alpha.targetSafe⟩
  let left1 := callerFront++callerAtCopies.map Copy.instruction
  let right1 := left1
  have h2 := b1.append run code source target _ _ _ _ _ _ b2
  have h3 := h2.append run code source target _ _ _ _ _ _ (by simpa only [Word.execute_append] using b3)
  have h4 := h3.append run code source target _ _ _ _ _ _ (by simpa only [Word.execute_append] using b4)
  have h5 := h4.append run code source target _ _ _ _ _ _ (by simpa only [Word.execute_append] using b5)
  let left := (((callerFront++callerAtCopies.map Copy.instruction)++callerAtCode cs)++callerAtReloads.map Copy.instruction)++alphaCode
  let right := (((callerFront++callerAtCopies.map Copy.instruction)++callerAtCode ct)++callerAtReloads.map Copy.instruction)++alphaCode
  refine ⟨left,right,rest5,callerLetter ts.machine,h5,?_,?_,?_,?_,?_,?_⟩
  · simpa only [left,right,Word.execute_append] using alpha.paired
  · simpa only [left,right,Word.execute_append] using alpha.roots
  · simpa only [left,Word.execute_append,callerAlphaPoint] using alpha.sourcePC
  · simpa only [right,Word.execute_append,callerAlphaPoint] using alpha.targetPC
  · intro accepted
    have components := at_components_aux run fs cs (callerAtEntry cs) ds ts rfl rfl
      (caller_at_final cs) rfl front.paired.sourceBase called.resources called.entryPC
    have bound := caller_letter_bound run (callerAtEntry cs) ts called.resources called.context components.2.2.1 accepted
    have keep9 : (Word.execute alphaCode ts).machine.x 9 = ts.machine.x 9 := SClean.RegisterPath.execute _ 9 ts
      ((gate_frame ⟨choose (ts.machine.x 3),choose_bound _⟩).2 9 (by decide))
    have keep11 : (Word.execute alphaCode ts).machine.x 11 = ts.machine.x 11 := SClean.RegisterPath.execute _ 11 ts
      ((gate_frame ⟨choose (ts.machine.x 3),choose_bound _⟩).2 11 (by decide))
    have index : ts.machine.x 9+ts.machine.x 11 = atIndex (callerAtEntry cs).machine := by
      rw [components.1,components.2.1,components.2.2.2,caller_front_components source]
    have finalBound : ((Word.execute alphaCode ts).machine.x 9+(Word.execute alphaCode ts).machine.x 11).toNat < run.a.n := by
      rw [keep9,keep11,index]
      exact bound
    simpa only [left,Word.execute_append,ts,ds,cs,fs] using finalBound
  · dsimp only [left]
    simp only [List.length_append]
    have positive : 0 < callerFront.length := by decide +kernel
    omega

#print axioms caller_head
end SDscan.Split.HelperIdent.Contextual
