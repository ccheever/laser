import SDscan.Split.HelperIdent.CallerHelperPrepare
import SDscan.Split.HelperIdent.CallerHelperSum
import SDscan.Split.HelperIdent.CallerHelperInvoke
import SDscan.Split.HelperIdent.CallerAfter
import SDscan.Split.HelperIdent.CallerCopyValues
import SDscan.Split.HelperIdent.Bridge

/-! [inferred] The accepted caller branch supplies fresh helper resources,
invokes the proved changed helper, restores its caller context and rejoins.
-- @ref LLP 0002.003#34-producers — complete the separately callable helper substitution.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure CallerTailResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) : Prop where
  bridge : Bridge run code source target left right rest
  pair : Pair run 2245 (Word.execute left source) (Word.execute right target)

 theorem caller_tail (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source) (roots : RootsEqual run.a source target)
    (sourcePC : source.machine.pc = run.a.imageBase+(8796#64)) (targetPC : target.machine.pc = run.a.imageBase+(8796#64))
    (bound : (source.machine.x 9+source.machine.x 11).toNat < run.a.n) :
    ∃ left right rest, CallerTailResult run code source target left right rest := by
  obtain ⟨rest1,sum⟩ := caller_helper_sum run code source target paired tail roots sourcePC targetPC
  let ss := Word.execute callerHelperSum source
  let st := Word.execute callerHelperSum target
  obtain ⟨rest2,copies⟩ := caller_helper_prepare run rest1 ss st sum.paired sum.sourceTail sum.roots sum.scratch sum.sourcePC sum.targetPC
  let cs := Word.execute (callerHelperCopies.map Copy.instruction) ss
  let ct := Word.execute (callerHelperCopies.map Copy.instruction) st
  have cspc : cs.machine.pc = run.a.imageBase+(8908#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ _ (caller_blocks_checked callerHelperCopies (by simp [callerBlocks])).2.2.2,sum.sourcePC,show (callerHelperCopies.map Copy.instruction).length = 23 from by decide +kernel]
    bv_omega
  have ctpc : ct.machine.pc = run.a.imageBase+(8908#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ _ (caller_blocks_checked callerHelperCopies (by simp [callerBlocks])).2.2.2,sum.targetPC,show (callerHelperCopies.map Copy.instruction).length = 23 from by decide +kernel]
    bv_omega
  have argument := copy_slot run ss callerHelperCopies sum.paired.sourceBase (caller_blocks_checked callerHelperCopies (by simp [callerBlocks])).1 8384 (by decide) (by decide)
  rw [show SPromote.Transfer.origins (callerHelperCopies.map Copy.pair) (100000+8384) = 3 from by decide +kernel] at argument
  have argValue : cs.machine.mem.readLE (run.a.frames+(8384#64)) 8 = source.machine.x 9+source.machine.x 11 :=
    argument.trans ((SPromote.WordView.register 3238 run.a.frames _ 3).trans (caller_helper_sum_fields source.machine).1)
  have argBound : (cs.machine.mem.readLE (run.a.frames+(8384#64)) 8).toNat ≤ run.a.n := by rw [argValue]; omega
  obtain ⟨helperLeft,helperRight,rest3,called⟩ := caller_helper_invoke run rest2 cs ct copies.paired copies.sourceTail cspc ctpc
    (helper_copy_cells run ss st sum.paired copies.values) (helper_copy_initialized run ss sum.paired.sourceBase) argBound
  let ds := Word.execute helperLeft cs
  let dt := Word.execute helperRight ct
  obtain ⟨rest4,after⟩ := caller_after run rest3 ds dt called.paired called.sourceTail called.cell called.sourcePC called.targetPC
  let left := ((callerHelperSum++callerHelperCopies.map Copy.instruction)++helperLeft)++callerAfter.map Copy.instruction
  let right := ((callerHelperSum++callerHelperCopies.map Copy.instruction)++helperRight)++callerAfter.map Copy.instruction
  have b1 : Bridge run code source target callerHelperSum callerHelperSum rest1 :=
    ⟨sum.split,sum.sourceTail,sum.sourceLocated,sum.targetLocated,sum.targetSafe⟩
  have b2 : Bridge run rest1 ss st (callerHelperCopies.map Copy.instruction) (callerHelperCopies.map Copy.instruction) rest2 :=
    ⟨copies.split,copies.sourceTail,copies.sourceLocated,copies.targetLocated,copies.targetSafe⟩
  have b3 : Bridge run rest2 cs ct helperLeft helperRight rest3 :=
    ⟨called.split,called.sourceTail,called.sourceLocated,called.targetLocated,called.targetSafe⟩
  have b4 : Bridge run rest3 ds dt (callerAfter.map Copy.instruction) (callerAfter.map Copy.instruction) rest4 :=
    ⟨after.split,after.sourceTail,after.sourceLocated,after.targetLocated,after.targetSafe⟩
  have h2 := b1.append run code source target _ _ _ _ _ _ b2
  have h3 := h2.append run code source target _ _ _ _ _ _ (by simpa only [Word.execute_append] using b3)
  have h4 := h3.append run code source target _ _ _ _ _ _ (by simpa only [Word.execute_append] using b4)
  have finalRoots : RootsEqual run.a (Word.execute (callerAfter.map Copy.instruction) ds) (Word.execute (callerAfter.map Copy.instruction) dt) := by
    intro q member
    exact (SPromote.WordView.register 3238 run.a.frames _ q).symm.trans ((after.values q.val member).trans (SPromote.WordView.register 3238 run.a.frames _ q))
  have finalSourcePC : (Word.execute (callerAfter.map Copy.instruction) ds).machine.pc = run.a.imageBase+(8980#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ _ (caller_blocks_checked callerAfter (by simp [callerBlocks])).2.2.2,called.sourcePC,show (callerAfter.map Copy.instruction).length = 17 from by decide +kernel]
    bv_omega
  have finalTargetPC : (Word.execute (callerAfter.map Copy.instruction) dt).machine.pc = run.a.imageBase+(8980#64) := by
    rw [Word.execute_machine,Recipe.linear_pc _ _ (caller_blocks_checked callerAfter (by simp [callerBlocks])).2.2.2,called.targetPC,show (callerAfter.map Copy.instruction).length = 17 from by decide +kernel]
    bv_omega
  have final := gate_join run 2245 (by decide) _ _ after.paired finalRoots finalSourcePC finalTargetPC
  refine ⟨left,right,rest4,h4,?_⟩
  simpa only [left,right,Word.execute_append] using final

#print axioms caller_tail
end SDscan.Split.HelperIdent.Contextual
