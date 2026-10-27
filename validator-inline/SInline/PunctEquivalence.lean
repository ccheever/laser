import SInline.PunctCall
import SInline.CodeContext
import SInline.Projection
import S4Shape.V2.ScanJoint.PunctCall

-- @ref LLP 0002.003#118-s4-the-route — compare the actual punctuation invocation with the generic inlined construct.
namespace SInline.Punct
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem source_statement : punct00.statement =
    .call ["$callResult377"] "punct" [.value (.local "c@1484"),.value (.local "$ifResult367")] punct00.site := rfl

 theorem call_equivalent (a : EntryInput) (source target : Config) (left right : BitVec 8)
    (sourceLive : LiveFrame S4Shape.V2.shapeScan source)
    (targetShape : target.frame.bindings.map (·.decl) = inlineScan.locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (leftRead : source.frame.read source.state "c@1484" = .ok (.bits .w8 left))
    (rightRead : source.frame.read source.state "$ifResult367" = .ok (.bits .w8 right)) :
    ∃ sourceAfter targetAfter,
      Checked S4Shape.V2.shapeProgram a punct00.statement source .normal [] sourceAfter ∧
      Checked inlineProgram a punct00.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ targetAfter.frame = target.frame ∧
      sourceAfter.callers = source.callers ∧ targetAfter.callers = target.callers ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  have declared : S4Shape.V2.shapeScan.locals.find? (·.name == "$callResult377") =
      some ⟨"$callResult377",.int .w32 .unsigned .machine,"$callResult377"⟩ := rfl
  obtain ⟨binding,found,type⟩ := binding_of_decl sourceLive.shape declared
  have rank : 0 < callRank source.frame.function := by rw [sourceLive.function]; decide
  have ranks : ∀ caller ∈ source.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have upper := sourceLive.callers caller member
    change 3 < callRank caller.frame.function at upper
    omega
  obtain ⟨sourceAfter,sourcePath,sourceFrame,sourceCallers,sourceOut,sourceMem,sourceInit,
    _sourceNext,_sourceFresh,sourceCells,_sourceLog,_codeBound,_twoByte⟩ :=
    S4Shape.V2.ScanJoint.PunctCall.punct_call_checked a (S4Shape.V2.ScanJoint.PunctLeaf.punct a)
      source "$callResult377" "c@1484" "$ifResult367" punct00.site left right found (by rw [type])
      (sourceLive.bounds binding (binding_member found)).1 leftRead rightRead
      (fun b member => (sourceLive.bounds b member).1) sourceLive.fresh rank ranks
  have targetLeft := beforeReads "c@1484" (.bits .w8 left) leftRead
  have targetRight := beforeReads "$ifResult367" (.bits .w8 right) rightRead
  have targetArguments : ∀ item ∈ items left right,
      Showcase.FragmentV1.eval target.frame target.state item.expression = .ok item.value := by
    intro item member
    change item ∈ [⟨_,.local "c@1484",.bits .w8 left⟩,⟨_,.local "$ifResult367",.bits .w8 right⟩] at member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact targetLeft
    · exact targetRight
  obtain ⟨targetAfter,targetPath,targetFrame,targetEffect,targetOut⟩ :=
    inline_call a target left right targetShape targetDistinct targetArguments
  have targetCallers := checked_callers targetPath
  have sourceKeep : ∀ n, n ≠ "$callResult377" →
      sourceAfter.frame.read sourceAfter.state n = source.frame.read source.state n := by
    intro n different
    exact read_preserved_except sourceLive.distinct
      (fun b member => (sourceLive.bounds b member).1) found sourceFrame sourceCells different
  refine ⟨sourceAfter,targetAfter,by simpa only [source_statement] using sourcePath,targetPath,
    sourceFrame,targetFrame,sourceCallers,targetCallers,?_,?_,?_⟩
  · intro n value read
    by_cases changed : n = "$callResult377"
    · subst n
      rw [sourceOut] at read
      cases read
      exact targetOut
    · rw [sourceKeep n changed] at read
      have member : n ∈ readonly := by
        unfold Frame.read at read
        obtain ⟨b,lookup,_⟩ := bind_ok.mp read
        have declared : n ∈ S4Shape.V2.shapeScan.locals.map (·.name) := by
          rw [←sourceLive.shape,List.map_map]
          exact List.mem_map.mpr ⟨b,binding_member lookup,binding_name lookup⟩
        exact List.mem_filter.mpr ⟨declared,by simpa only [bne_iff_ne] using changed⟩
      change targetAfter.frame.read targetAfter.state n = .ok value
      rw [targetFrame,targetEffect.2.2.2.2.2 n member]
      exact beforeReads n value read
  · exact sourceMem.trans (beforePublic.memory.trans targetEffect.2.1.symm)
  · exact sourceInit.trans (beforePublic.initialized.trans targetEffect.2.2.1.symm)

#print axioms call_equivalent
end SInline.Punct
