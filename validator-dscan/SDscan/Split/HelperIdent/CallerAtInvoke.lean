import SDscan.Split.HelperIdent.GateMeta
import SDscan.Split.HelperIdent.CallerLocated

/-! [inferred] The vendor caller's actual BL/byte-at/RET expansion obtains
callee resources from its safe source continuation and fresh argument homes.
-- @ref LLP 0002.003#34-producers — expand the real caller invocation.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerAtCall : Instr := one_target_instruction% 2159
def callerAtEntry (s : FragmentV1Machine.State) : FragmentV1Machine.State := Word.exec callerAtCall s
def callerAtCode (s : FragmentV1Machine.State) : List Instr := [callerAtCall]++atPath (atInside (callerAtEntry s).machine)

 theorem caller_at_final (s : FragmentV1Machine.State) : atFinal (callerAtEntry s) = Word.execute (callerAtCode s) s := rfl

structure CallerAtResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (rest : List Instr) : Prop where
  split : code = callerAtCode source++rest
  sourceTail : Tail run rest (Word.execute (callerAtCode source) source)
  sourceLocated : Word.Located SShape.shapedImage (callerAtCode source) source
  targetLocated : Word.Located localImage (callerAtCode target) target
  targetSafe : Word.Safe (callerAtCode target) target
  paired : GateMeta run (Word.execute (callerAtCode source) source) (Word.execute (callerAtCode target) target)
  entryPC : (callerAtEntry source).machine.pc = (callerAtEntry source).entry.input.imageBase+(5068#64)
  context : SourceContext run (callerAtEntry source)
  resources : AtResources run.a (callerAtEntry source)
  summary : AtPairResult run (callerAtEntry source) (callerAtEntry target)
  sourcePC : (Word.execute (callerAtCode source) source).machine.pc = run.a.imageBase+(8640#64)
  targetPC : (Word.execute (callerAtCode target) target).machine.pc = run.a.imageBase+(8640#64)

 theorem caller_at_invoke (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (sourcePC : source.machine.pc = run.a.imageBase+(8636#64)) (targetPC : target.machine.pc = run.a.imageBase+(8636#64))
    (cells : ∀ off ∈ [2224,2272,2280], CellPair run.a off source target) :
    ∃ rest, CallerAtResult run code source target rest := by
  have ll := caller_one_located SShape.shapedImage caller_in_source SShape.DecodeFacts.instruction_count 32 (by decide) callerAtCall (by decide +kernel) source
    (by rw [paired.sourceInput run source target]; exact sourcePC)
  have rl := caller_one_located localImage caller_in_target local_instruction_count 32 (by decide) callerAtCall (by decide +kernel) target
    (by rw [paired.targetInput run source target]; exact targetPC)
  obtain ⟨rest1,split1,tail1,_⟩ := Tail.consume run code [callerAtCall] source tail ll
  let left := callerAtEntry source
  let right := callerAtEntry target
  have lb : left.machine.x 6 = run.a.frames := by
    change (Arm64.exec callerAtCall source.machine).x 6 = _
    rw [callerAtCall,call_register source.machine _ 6 (by decide)]
    exact paired.sourceBase
  have rb : right.machine.x 6 = run.a.frames := by
    change (Arm64.exec callerAtCall target.machine).x 6 = _
    rw [callerAtCall,call_register target.machine _ 6 (by decide)]
    exact paired.targetBase
  have lp : left.machine.pc = left.entry.input.imageBase+(5068#64) := by
    change source.machine.pc+(0xfffffffffffff210#64) = source.entry.input.imageBase+(5068#64)
    rw [paired.sourceInput run source target,sourcePC]
    bv_omega
  have rp : right.machine.pc = right.entry.input.imageBase+(5068#64) := by
    change target.machine.pc+(0xfffffffffffff210#64) = target.entry.input.imageBase+(5068#64)
    rw [paired.targetInput run source target,targetPC]
    bv_omega
  have located := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count left
    (by rw [lb]; exact run.entry.frameNoWrap) lp
  obtain ⟨rest2,split2,tail2,safe2⟩ := Tail.consume run rest1 (atPath (atInside left.machine)) left tail1 located
  have resources := at_source_resources run left lb (paired.sourceRegion run source target) tail1.context.available (Tail.homes run rest1 left tail1) lp safe2
  have memory : SPromote.MemoryFrame.EqualOn (Common run.a) left right := call_memory_pair run.a source target _ paired.memory
  have related (off : Nat) (member : off ∈ [2224,2272,2280]) : CellPair run.a off left right := call_cell_pair run.a off source target _ (cells off member)
  have available := available_pair run left right (paired.regions run source target) resources.available memory
  have targetResources := at_target_resources run left right resources rb (paired.targetRegion run source target) available
    (related 2224 (by decide)) (related 2272 (by decide)) (related 2280 (by decide))
  have summary := at_pair run left right resources targetResources.1 targetResources.2 memory lp rp
  have fullLeft : Word.Located SShape.shapedImage (callerAtCode source) source := (Word.located_append _ _ _ _).mpr ⟨ll,summary.sourceLocated⟩
  have fullRight : Word.Located localImage (callerAtCode target) target := (Word.located_append _ _ _ _).mpr ⟨rl,summary.targetLocated⟩
  have fullMemory : SPromote.MemoryFrame.EqualOn (Common run.a) (Word.execute (callerAtCode source) source) (Word.execute (callerAtCode target) target) := by
    simpa only [left,right,callerAtCode,Word.execute_append,word_singleton,callerAtEntry,atFinal] using summary.memory
  refine ⟨rest2,?_,?_,fullLeft,fullRight,?_,paired.after run source target _ _ fullLeft fullRight fullMemory,lp,tail1.context,resources,summary,?_,?_⟩
  · rw [split1,split2]
    simp only [left,callerAtCode,List.append_assoc]
  · simpa only [left,callerAtCode,Word.execute_append,word_singleton,callerAtEntry] using tail2
  · exact (Word.safe_append _ _ _).mpr ⟨noAccess_safe [callerAtCall] (by decide +kernel) target,summary.targetSafe⟩
  · rw [callerAtCode,Word.execute_append,word_singleton]
    change (atFinal left).machine.pc = _
    rw [summary.sourcePC]
    change (Arm64.exec callerAtCall source.machine).x 30 = _
    rw [callerAtCall,call_lr,sourcePC]
    bv_omega
  · rw [callerAtCode,Word.execute_append,word_singleton]
    change (atFinal right).machine.pc = _
    rw [summary.targetPC]
    change (Arm64.exec callerAtCall target.machine).x 30 = _
    rw [callerAtCall,call_lr,targetPC]
    bv_omega

#print axioms caller_at_invoke
end SDscan.Split.HelperIdent.Contextual
