import SDscan.Split.HelperIdent.CallerShared
import SDscan.Split.HelperIdent.HelperCall

/-! [inferred] The vendor helper BL and actual helper body return together
with the paired fresh result word; all private scan spills remain dead.
-- @ref LLP 0002.003#34-producers — compose the changed helper at its real LR boundary.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerHelperCall : Instr := one_target_instruction% 2227

structure CallerHelperResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) : Prop where
  split : code = left++rest
  sourceTail : Tail run rest (Word.execute left source)
  sourceLocated : Word.Located SShape.shapedImage left source
  targetLocated : Word.Located localImage right target
  targetSafe : Word.Safe right target
  paired : GateMeta run (Word.execute left source) (Word.execute right target)
  cell : CellPair run.a 8440 (Word.execute left source) (Word.execute right target)
  sourcePC : (Word.execute left source).machine.pc = run.a.imageBase+(8912#64)
  targetPC : (Word.execute right target).machine.pc = run.a.imageBase+(8912#64)

 theorem caller_helper_invoke (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (sourcePC : source.machine.pc = run.a.imageBase+(8908#64)) (targetPC : target.machine.pc = run.a.imageBase+(8908#64))
    (cells : ∀ off ∈ helperInputs, CellPair run.a off source target)
    (initialized : ∀ off ∈ helperInputs, SlotInitialized source (run.a.frames+BitVec.ofNat 64 off))
    (bound : (source.machine.mem.readLE (run.a.frames+(8384#64)) 8).toNat ≤ run.a.n) :
    ∃ left right rest, CallerHelperResult run code source target left right rest := by
  have ll := caller_one_located SShape.shapedImage caller_in_source SShape.DecodeFacts.instruction_count 100 (by decide) callerHelperCall (by decide +kernel) source
    (by rw [paired.sourceInput run source target]; exact sourcePC)
  have rl := caller_one_located localImage caller_in_target local_instruction_count 100 (by decide) callerHelperCall (by decide +kernel) target
    (by rw [paired.targetInput run source target]; exact targetPC)
  obtain ⟨rest1,split1,tail1,_⟩ := Tail.consume run code [callerHelperCall] source tail ll
  let leftState := Word.exec callerHelperCall source
  let rightState := Word.exec callerHelperCall target
  have lb : leftState.machine.x 6 = run.a.frames := by
    change (Arm64.exec callerHelperCall source.machine).x 6 = _
    rw [callerHelperCall,call_register source.machine _ 6 (by decide)]
    exact paired.sourceBase
  have rb : rightState.machine.x 6 = run.a.frames := by
    change (Arm64.exec callerHelperCall target.machine).x 6 = _
    rw [callerHelperCall,call_register target.machine _ 6 (by decide)]
    exact paired.targetBase
  have lp : leftState.machine.pc = leftState.entry.input.imageBase+(7312#64) := by
    change source.machine.pc+(0xfffffffffffff9c4#64) = source.entry.input.imageBase+(7312#64)
    rw [sourcePC,paired.sourceInput run source target]
    bv_omega
  have rp : rightState.machine.pc = rightState.entry.input.imageBase+(7312#64) := by
    change target.machine.pc+(0xfffffffffffff9c4#64) = target.entry.input.imageBase+(7312#64)
    rw [targetPC,paired.targetInput run source target]
    bv_omega
  have memory : SPromote.MemoryFrame.EqualOn (Common run.a) leftState rightState := call_memory_pair run.a source target _ paired.memory
  have cells1 (off : Nat) (member : off ∈ helperInputs) : CellPair run.a off leftState rightState := call_cell_pair run.a off source target _ (cells off member)
  have init1 (off : Nat) (member : off ∈ helperInputs) : SlotInitialized leftState (run.a.frames+BitVec.ofNat 64 off) := by
    intro j jb
    dsimp only [leftState,callerHelperCall]
    rw [(call_frame source _ _).2]
    exact initialized off member j jb
  have lr : leftState.machine.x 30 = rightState.machine.x 30 := by
    change (Arm64.exec callerHelperCall source.machine).x 30 = (Arm64.exec callerHelperCall target.machine).x 30
    rw [callerHelperCall,call_lr,call_lr,sourcePC,targetPC]
  obtain ⟨lcode,rcode,rest2,result⟩ := helper_call run rest1 leftState rightState tail1 lb rb paired.targetEntry lp rp memory cells1 init1 lr bound
  let left := [callerHelperCall]++lcode
  let right := [callerHelperCall]++rcode
  have fullLeft : Word.Located SShape.shapedImage left source := (Word.located_append _ _ _ _).mpr ⟨ll,result.sourceLocated⟩
  have fullRight : Word.Located localImage right target := (Word.located_append _ _ _ _).mpr ⟨rl,result.targetLocated⟩
  have fullMemory : SPromote.MemoryFrame.EqualOn (Common run.a) (Word.execute left source) (Word.execute right target) := by
    simpa only [left,right,leftState,rightState,Word.execute_append,word_singleton] using result.memory
  refine ⟨left,right,rest2,?_,?_,fullLeft,fullRight,?_,paired.after run source target _ _ fullLeft fullRight fullMemory,?_,?_,?_⟩
  · rw [split1,result.split]
    simp only [left,List.append_assoc]
  · simpa only [left,leftState,Word.execute_append,word_singleton] using result.sourceTail
  · exact (Word.safe_append _ _ _).mpr ⟨noAccess_safe _ rfl target,result.targetSafe⟩
  · simpa only [left,right,leftState,rightState,Word.execute_append,word_singleton] using result.cell
  · change (Word.execute ([callerHelperCall]++lcode) source).machine.pc = _
    rw [Word.execute_append,word_singleton]
    rw [result.sourcePC]
    change (Arm64.exec callerHelperCall source.machine).x 30 = _
    rw [callerHelperCall,call_lr,sourcePC]
    bv_omega
  · change (Word.execute ([callerHelperCall]++rcode) target).machine.pc = _
    rw [Word.execute_append,word_singleton]
    rw [result.targetPC]
    change (Arm64.exec callerHelperCall source.machine).x 30 = _
    rw [callerHelperCall,call_lr,sourcePC]
    bv_omega

#print axioms caller_helper_invoke
end SDscan.Split.HelperIdent.Contextual
