import SInline.EmitSource
import SInline.EmitCall
import SInline.EmitModel
import SInline.CodeContext

/-!
[inferred] A single source/clone comparison is instantiated by the seven finite
certificates. The source call really prepares and returns; the clone really
executes its snapshots. Caller names and public bytes agree afterwards even
when earlier calls have given the two sides different private counters.
-- @ref LLP 0002.003#118-s4-the-route — close the first actual call-substitution instance without replaying each site body.
-/
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
open S4Shape.EmitProof S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

private theorem declared_of_read {frame : Frame} {state : State} {locals : List Local} {n : Name} {value : Value} (shape : frame.bindings.map (·.decl) = locals)
    (read : frame.read state n = .ok value) : n ∈ locals.map (·.name) := by
  unfold Frame.read at read
  obtain ⟨binding,found,_stored⟩ := bind_ok.mp read
  rw [←shape,List.map_map]
  exact List.mem_map.mpr ⟨binding,binding_member found,binding_name found⟩

theorem emit_call_equivalent (site : Call) (cert : EmitCertificate site)
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction site) source)
    (sourceBundle : StateBundle source (callerStateName site) slots)
    (sourceInputs : Inputs source (s.values (callerStateName site)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" site.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction site).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt site.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a site.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  have targetInputs : Inputs target (Alpha.renameEnv cert.expansion.name (s.values "s@989")) := by
    rw [cert.stateMap]
    intro pair member
    exact beforeReads pair.1 pair.2 (sourceInputs pair member)
  have targetArguments : ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval target.frame target.state item.expression = .ok item.value := by
    intro item member
    exact CodeContext.eval_same beforeReads lengths item.expression item.value (arguments item member)
  obtain ⟨sourceAfter,sourcePath,sourceFrame,sourceTodo,sourceCallers,_sourceEffect,sourceKeep,sourceOut,sourceMem,sourceInit⟩ :=
    EmitSource.call (sourceFunction site) (callerStateName site) a source slots s kind begin finish col available
      site.arguments site.site sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage bounds
  obtain ⟨targetAfter,targetPath,targetFrame,targetKeep,targetMem,targetInit,_targetLog,targetOut,_targetModel⟩ :=
    emit_call_replacement site cert a target s kind begin finish col available targetShape targetDistinct
      targetInputs targetArguments tokens bounds
  have model := Emit.flat_bytes a source.state target.state s kind begin finish col beforePublic
  refine ⟨sourceAfter,targetAfter,?_,targetPath,sourceFrame,sourceTodo,sourceCallers,targetFrame,?_,
    ⟨sourceMem.trans (model.memory.trans targetMem.symm),sourceInit.trans (model.initialized.trans targetInit.symm)⟩⟩
  · simpa only [cert.sourceStatement] using sourcePath
  · change Inputs targetAfter (Alpha.renameEnv cert.expansion.name
      (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989")) at targetOut
    rw [cert.stateMap] at targetOut
    intro n value read
    by_cases changed : n = callerStateName site++".ntok"
    · subst n
      have sourceResult := sourceOut (callerStateName site++".ntok",u64 (s.ntok+(if s.nref = 0 then 1 else 0)))
        (by simp [LexState.values])
      rw [sourceResult] at read
      cases read
      exact targetOut (callerStateName site++".ntok",u64 (s.ntok+(if s.nref = 0 then 1 else 0)))
        (by simp [LexState.values])
    · rw [sourceKeep n changed] at read
      have declared := declared_of_read sourceLive.shape read
      have protected_ : n ∈ protectedCaller site cert.expansion := by
        apply List.mem_filter.mpr
        refine ⟨declared,?_⟩
        simp only [cert.ntokName,bne_iff_ne]
        exact changed
      change targetAfter.frame.read targetAfter.state n = .ok value
      rw [targetKeep n protected_]
      exact beforeReads n value read


#print axioms emit_call_equivalent
end SInline.Sites
