import SDscan.Split.HelperIdent.CallerAtFields
import SDscan.Split.HelperIdent.CommonWords

/-! [inferred] Small named projections interpret symbolic copy origins;
no complete machine heap or trace is evaluated in the kernel.
-- @ref LLP 0002.003#34-producers — retain semantic caller arithmetic roots.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem copy_gp (run : Run 0) (s : FragmentV1Machine.State) (ops : List (Copy 3238))
    (base : s.machine.x 6 = run.a.frames) (safeBase : ∀ op ∈ ops, op.baseSafe) (q : Fin 31) :
    (Word.execute (ops.map Copy.instruction) s).machine.x q =
      SPromote.WordView.view 3238 run.a.frames s.machine (SPromote.Transfer.origins (ops.map Copy.pair) q.val) :=
  (SPromote.WordView.register 3238 run.a.frames _ q).symm.trans
    (Contextual.copy_word run.a s ops base run.entry.frameNoWrap safeBase q.val)

 theorem copy_slot (run : Run 0) (s : FragmentV1Machine.State) (ops : List (Copy 3238))
    (base : s.machine.x 6 = run.a.frames) (safeBase : ∀ op ∈ ops, op.baseSafe)
    (offset : Nat) (align : offset%8 = 0) (bound : offset+8 ≤ 25904) :
    (Word.execute (ops.map Copy.instruction) s).machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      SPromote.WordView.view 3238 run.a.frames s.machine (SPromote.Transfer.origins (ops.map Copy.pair) (100000+offset)) :=
  (Contextual.view_slot_at run.a.frames _ offset align bound).symm.trans
    (Contextual.copy_word run.a s ops base run.entry.frameNoWrap safeBase (100000+offset))

 theorem at_saves_values (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames) :
    (Word.execute (callerAtCopies.map Copy.instruction) s).machine.mem.readLE (run.a.frames+(8976#64)) 8 = s.machine.x 9 ∧
    (Word.execute (callerAtCopies.map Copy.instruction) s).machine.mem.readLE (run.a.frames+(9000#64)) 8 = s.machine.x 4 := by
  have safeBase := (Contextual.caller_blocks_checked callerAtCopies (by simp [Contextual.callerBlocks])).1
  have left := copy_slot run s callerAtCopies base safeBase 8976 (by decide) (by decide)
  have right := copy_slot run s callerAtCopies base safeBase 9000 (by decide) (by decide)
  rw [show SPromote.Transfer.origins (callerAtCopies.map Copy.pair) (100000+8976) = 9 from by decide +kernel] at left
  rw [show SPromote.Transfer.origins (callerAtCopies.map Copy.pair) (100000+9000) = 4 from by decide +kernel] at right
  exact ⟨left.trans (SPromote.WordView.register 3238 run.a.frames _ 9),right.trans (SPromote.WordView.register 3238 run.a.frames _ 4)⟩

 theorem at_reload_values (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames) :
    (Word.execute (callerAtReloads.map Copy.instruction) s).machine.x 9 = s.machine.mem.readLE (run.a.frames+(8976#64)) 8 ∧
    (Word.execute (callerAtReloads.map Copy.instruction) s).machine.x 11 = s.machine.mem.readLE (run.a.frames+(9000#64)) 8 ∧
    (Word.execute (callerAtReloads.map Copy.instruction) s).machine.x 3 = s.machine.mem.readLE (run.a.frames+(2288#64)) 8 := by
  have safeBase := (Contextual.caller_blocks_checked callerAtReloads (by simp [Contextual.callerBlocks])).1
  have nine := copy_gp run s callerAtReloads base safeBase 9
  have eleven := copy_gp run s callerAtReloads base safeBase 11
  have three := copy_gp run s callerAtReloads base safeBase 3
  rw [show SPromote.Transfer.origins (callerAtReloads.map Copy.pair) (9 : Fin 31).val = 108976 from by decide +kernel] at nine
  rw [show SPromote.Transfer.origins (callerAtReloads.map Copy.pair) (11 : Fin 31).val = 109000 from by decide +kernel] at eleven
  rw [show SPromote.Transfer.origins (callerAtReloads.map Copy.pair) (3 : Fin 31).val = 102288 from by decide +kernel] at three
  exact ⟨nine.trans (Contextual.view_slot_at run.a.frames _ 8976 (by decide) (by decide)),
    eleven.trans (Contextual.view_slot_at run.a.frames _ 9000 (by decide) (by decide)),
    three.trans (Contextual.view_slot_at run.a.frames _ 2288 (by decide) (by decide))⟩

#print axioms at_reload_values
end SDscan.Split.HelperIdent
