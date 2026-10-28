import SInline.EmitAliasInputs
import SInline.SourceCall

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — the original literal emit call restores any caller prefix with its direct aliases intact.
namespace SInline.EmitSource
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2 S4Shape.EmitProof S4Shape.Callee Simple
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false

theorem call (callerFunction : Function) (stateName : Name) (a : EntryInput) (c : Config) (slots : StateSlots)
    (s : LexState) (kind begin finish col available : Nat) (arguments : List CallArg) (site : Site)
    (live : LiveFrame callerFunction c) (bundle : StateBundle c stateName slots)
    (inputs : Inputs c (s.values stateName))
    (ready : FrameReady shapeEmit (S4Shape.V2.RootMemory.DirectEmit.emitEntry a c slots kind begin finish col))
    (prepared : prepareCall shapeProgram c [] "emit" arguments = .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a c slots kind begin finish col))
    (storage : InputContract lexerS3 a memory) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final, Nonempty (Prefix shapeProgram a {c with todo := .stmt (.call [] "emit" arguments site)::c.todo} final) ∧
      final.frame = c.frame ∧ final.todo = c.todo ∧ final.callers = c.callers ∧
      Effect callerFunction c final (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) [stateName++".ntok"] ∧
      (∀ n, n ≠ stateName++".ntok" → final.frame.read final.state n = c.frame.read c.state n) ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values stateName) ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized := by
  let entry := S4Shape.V2.RootMemory.DirectEmit.emitEntry a c slots kind begin finish col
  have entryBundle : StateBundle entry "s@989" slots := EmitAlias.emit_bundle stateName bundle
  have tokens : entry.frame.buffer "toks" = .ok (tokenBuffer a) := by
    simp [entry,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitFrame,Frame.buffer,tokenBuffer,Option.toExcept]
  obtain ⟨emitted⟩ := S4Shape.V2.RootMemory.DirectEmit.body_run a entry s kind begin finish col available ready tokens storage bounds
    (EmitAlias.emit_inputs stateName bundle (bundle.holds inputs))
  let resumed : Config := ⟨emitted.exit.state,c.frame,c.todo,c.callers⟩
  have callers : emitted.exit.callers = ⟨c.frame,c.todo,[]⟩::c.callers := by
    simpa only [entry,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee] using emitted.effect.2.1
  have returned : returnValues emitted.exit [] = .ok (.next resumed) := by
    have step_ := return_frame emitted.exit.frame ⟨c.frame,c.todo,[]⟩ c.callers emitted.exit.state emitted.exit.state
      emitted.exit.todo [] (by rw [emitted.effect.1]; rfl) (by rw [emitted.effect.1]; rfl) rfl
    change returnValues {emitted.exit with callers := ⟨c.frame,c.todo,[]⟩::c.callers} [] = _ at step_
    rw [←callers] at step_
    exact step_
  have setup : CallSetup shapeProgram shapeEmit {c with todo := .stmt (.call [] "emit" arguments site)::c.todo} entry :=
    ⟨[],"emit",arguments,site,c.todo,rfl,rfl,prepared⟩
  have grown : c.state.nextCell ≤ emitted.exit.state.nextCell := by
    have bound := emitted.effect.2.2.1
    change c.state.nextCell+12 ≤ emitted.exit.state.nextCell at bound
    omega
  have afterInputs : Inputs resumed (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values stateName) :=
    (bundle.after (t := resumed) rfl grown).inputs ((entryBundle.after (t := emitted.exit) emitted.effect.1 emitted.effect.2.2.1).holds emitted.values)
  have effects := EmitAlias.restored callerFunction stateName a c resumed emitted.exit slots s kind begin finish col
    (if s.nref = 0 then 1 else 0) live bundle inputs afterInputs rfl rfl rfl emitted.effect
  refine ⟨resumed,call_prefix setup emitted.checked.segment emitted.checked.safe emitted.checked.immutable returned,
    rfl,rfl,rfl,effects.1,effects.2,afterInputs,?_,?_⟩
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.memory
  · by_cases zero : s.nref = 0 <;>
      simpa only [resumed,entry,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell,flatModel,zero,
        ite_true,ite_false,storeToken,storedState,recordAccess,State.markInitialized] using emitted.initialized

#print axioms call
end SInline.EmitSource
