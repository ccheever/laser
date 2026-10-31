import SDscan.Split.HelperIdent.CallerCopyFacts
import SDscan.Split.HelperIdent.CallFields

/-! [inferred] The caller's saved cursor components survive byte-at and are
reloaded before the helper argument is recomputed.
-- @ref LLP 0002.003#34-producers — derive the EOF bound from actual caller saves.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem at_vendor_home (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames)
    (pc : s.machine.pc = s.entry.input.imageBase+(5068#64)) (offset : Nat) (member : offset ∈ [8976,9000]) :
    (atFinal s).machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      s.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> decide
  have located := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count s
    (by rw [base]; exact run.entry.frameNoWrap) pc
  apply slot_read run.a.frames offset bounds.1 bounds.2 _ s base run.entry.frameNoWrap ?_ (source_reserved _ _ located)
  have checked : ∀ inside : Bool, ∀ off ∈ [8976,9000], (atPath inside).all (slotKeeps off) = true := by decide +kernel
  exact checked _ offset member

 theorem caller_at_argument (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames) :
    (Word.execute (callerAtCopies.map Copy.instruction) s).machine.mem.readLE (run.a.frames+(2224#64)) 8 = s.machine.x 3 := by
  have value := Contextual.copy_word run.a s callerAtCopies base run.entry.frameNoWrap (Contextual.caller_blocks_checked _ (by simp [Contextual.callerBlocks])).1 102224
  rw [show SPromote.Transfer.origins (callerAtCopies.map Copy.pair) 102224 = 3 from by decide +kernel] at value
  change (Word.execute (callerAtCopies.map Copy.instruction) s).machine.mem.readLE (run.a.frames+(2224#64)) 8 = s.machine.x 3 at value
  exact value


#print axioms at_vendor_home
end SDscan.Split.HelperIdent
