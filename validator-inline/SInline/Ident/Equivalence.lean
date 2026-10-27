import SInline.Ident.Call
import SInline.ScalarReturn
import SInline.CodeContext
import S4Shape.V2.IdentRun
import S4Shape.V2.Prep.IdentCall

-- @ref LLP 0002.003#118-s4-the-route — the identifier instance compares real prepare/loop/return with the cloned loop and local result assignment.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.Callee S4Shape.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem source_statement : Sites.ident00.statement = .call ["$callResult71"] "ident_end"
    [.buffer "b",.value (.local "i@1393"),.value (.local "end@1289")] Sites.ident00.site := rfl

 theorem call_equivalent_with_effect (a : EntryInput) (source target : Config) (start limit : Nat)
    (sourceLive : LiveFrame S4Shape.V2.shapeScan source)
    (sourceContext : S4Shape.V2.IdentProof.RangeContext a (rangeIdentCallee a source "$callResult71" start limit))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source ["$callResult71"] "ident_end"
      Sites.ident00.arguments = .ok {rangeIdentCallee a source "$callResult71" start limit with
        todo := [.stmt S4Shape.V2.shapeIdent.body]})
    (targetContext : RangeContext a target)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ items start limit,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (lower : start ≤ limit) (upper : limit ≤ a.n) :
    ∃ sourceAfter targetAfter result,
      Nonempty (Prefix S4Shape.V2.shapeProgram a
        {source with todo := .stmt Sites.ident00.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a Sites.ident00.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ targetAfter.frame = target.frame ∧
      sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.callers = target.callers ∧
      sourceAfter.frame.read sourceAfter.state "$callResult71" = .ok (u64 result) ∧
      targetAfter.frame.read targetAfter.state "$callResult71" = .ok (u64 result) ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state ∧
      AllocReadEffect callerReadonly target.frame target.state targetAfter.state := by
  let base := rangeIdentCallee a source "$callResult71" start limit
  let caller := {source with todo := .stmt Sites.ident00.statement::source.todo}
  have rank : 1 < callRank source.frame.function := by rw [sourceLive.function]; decide
  have ranks : ∀ caller ∈ source.callers, 1 < callRank caller.frame.function := by
    intro caller member
    have bound := sourceLive.callers caller member
    change 3 < callRank caller.frame.function at bound
    omega
  have ready : FrameReady S4Shape.V2.shapeIdent base := rangeIdent_ready sourceLive.fresh rank ranks
  obtain ⟨result,stopped,count,sourceBody,sourceSafe,sourceImmutable,sourceStop,sourceEffect⟩ :=
    S4Shape.V2.IdentProof.range_function_run a base start limit sourceContext ready
      (rangeIdent_inputs a source "$callResult71" start limit) lower upper
  have declared : S4Shape.V2.shapeScan.locals.find? (·.name == "$callResult71") =
      some ⟨"$callResult71",.int .w64 .unsigned .size,"$callResult71"⟩ := rfl
  obtain ⟨binding,found,type⟩ := binding_of_decl sourceLive.shape declared
  let setup : CallSetup S4Shape.V2.shapeProgram S4Shape.V2.shapeIdent caller base :=
    ⟨["$callResult71"],"ident_end",Sites.ident00.arguments,Sites.ident00.site,source.todo,
      rfl,rfl,sourcePrepared⟩
  have lookup : S4Shape.V2.shapeProgram.function "ident_end" = .ok S4Shape.V2.shapeIdent := by
    unfold Program.function
    rw [S4Shape.V2.functions_exact]
    rfl
  have privateHomes : ∀ b ∈ base.frame.bindings, caller.state.nextCell ≤ b.cell := by
    intro b member
    change b ∈ (rangeIdentFrame source.state.nextCell _).bindings at member
    simp only [rangeIdentFrame,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl <;> dsimp [caller] <;> omega
  have preparedCells : ∀ cell, cell < caller.state.nextCell → base.state.cells cell = caller.state.cells cell := by
    intro cell old
    change cell < source.state.nextCell at old
    simp only [base,rangeIdentCallee,State.setCell,if_neg (by omega : cell ≠ source.state.nextCell+1),
      if_neg (by omega : cell ≠ source.state.nextCell)]
    rfl
  obtain ⟨sourceAfter,sourcePath,sourceFrame,sourceTodo,sourceCallers,sourceOut,sourceKeep,sourceMem,sourceInit⟩ :=
    ScalarReturn.call S4Shape.V2.shapeProgram a S4Shape.V2.shapeIdent caller base setup lookup
      "$callResult71" rfl binding found (u64 result) (by rw [type]; rfl) rfl (by rfl)
      sourceLive.distinct (fun b member => (sourceLive.bounds b member).1) privateHomes preparedCells
      ⟨count,sourceBody,sourceSafe,sourceImmutable⟩ sourceEffect
  have targetArguments : ∀ item ∈ items start limit,
      Showcase.FragmentV1.eval target.frame target.state item.expression = .ok item.value := by
    intro item member
    exact CodeContext.eval_same beforeReads lengths _ _ (arguments item member)
  obtain ⟨targetAfter,targetResult,targetPath,targetFrame,targetEffect,targetOut,targetStop⟩ :=
    inline_call a target start limit targetContext lower upper targetArguments
  have same : targetResult = result := by
    apply first_stop_unique (fun i => identAdmit a source.state.mem i limit)
    · simpa only [beforePublic.memory] using targetStop
    · exact sourceStop
  subst targetResult
  refine ⟨sourceAfter,targetAfter,result,sourcePath,targetPath,sourceFrame,targetFrame,sourceTodo,sourceCallers,
    checked_callers targetPath,sourceOut,targetOut,?_,⟨sourceMem.trans (beforePublic.memory.trans targetEffect.memory.symm),
      sourceInit.trans (beforePublic.initialized.trans targetEffect.initialized.symm)⟩,targetEffect⟩
  intro n value read
  by_cases changed : n = "$callResult71"
  · subst n
    rw [sourceOut] at read
    cases read
    exact targetOut
  · rw [sourceKeep n changed] at read
    have member : n ∈ callerReadonly := by
      unfold Frame.read at read
      obtain ⟨b,lookup,_⟩ := bind_ok.mp read
      have declared : n ∈ S4Shape.V2.shapeScan.locals.map (·.name) := by
        rw [←sourceLive.shape,List.map_map]
        exact List.mem_map.mpr ⟨b,binding_member lookup,binding_name lookup⟩
      exact List.mem_filter.mpr ⟨declared,by simpa only [bne_iff_ne] using changed⟩
    change targetAfter.frame.read targetAfter.state n = .ok value
    rw [targetFrame,targetEffect.params n member]
    exact beforeReads n value read

 theorem call_equivalent (a : EntryInput) (source target : Config) (start limit : Nat)
    (sourceLive : LiveFrame S4Shape.V2.shapeScan source)
    (sourceContext : S4Shape.V2.IdentProof.RangeContext a (rangeIdentCallee a source "$callResult71" start limit))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source ["$callResult71"] "ident_end"
      Sites.ident00.arguments = .ok {rangeIdentCallee a source "$callResult71" start limit with
        todo := [.stmt S4Shape.V2.shapeIdent.body]})
    (targetContext : RangeContext a target)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ items start limit,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (lower : start ≤ limit) (upper : limit ≤ a.n) :
    ∃ sourceAfter targetAfter result,
      Nonempty (Prefix S4Shape.V2.shapeProgram a
        {source with todo := .stmt Sites.ident00.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a Sites.ident00.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ targetAfter.frame = target.frame ∧
      sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.callers = target.callers ∧
      sourceAfter.frame.read sourceAfter.state "$callResult71" = .ok (u64 result) ∧
      targetAfter.frame.read targetAfter.state "$callResult71" = .ok (u64 result) ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  obtain ⟨sourceAfter,targetAfter,result,h1,h2,h3,h4,h5,h6,h7,h8,h9,h10,h11,_⟩ :=
    call_equivalent_with_effect a source target start limit sourceLive sourceContext sourcePrepared targetContext
      beforeReads beforePublic lengths arguments lower upper
  exact ⟨sourceAfter,targetAfter,result,h1,h2,h3,h4,h5,h6,h7,h8,h9,h10,h11⟩

#print axioms call_equivalent_with_effect
#print axioms call_equivalent
end SInline.Ident
