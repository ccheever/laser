import SInline.EmitEquivalence

-- @ref LLP 0002.003#118-s4-the-route — each original emit site is an explicit instance of the one proved comparison.
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
open S4Shape.EmitProof S4Shape.Callee

theorem emit00_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit00) source)
    (sourceBundle : StateBundle source (callerStateName emit00) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit00)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit00.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit00).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit00Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit00.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit00.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit00 emit00Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

theorem emit01_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit01) source)
    (sourceBundle : StateBundle source (callerStateName emit01) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit01)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit01.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit01).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit01Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit01.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit01.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit01 emit01Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

theorem emit02_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit02) source)
    (sourceBundle : StateBundle source (callerStateName emit02) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit02)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit02.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit02).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit02Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit02.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit02.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit02 emit02Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

theorem emit03_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit03) source)
    (sourceBundle : StateBundle source (callerStateName emit03) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit03)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit03.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit03).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit03Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit03.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit03.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit03 emit03Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

theorem emit04_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit04) source)
    (sourceBundle : StateBundle source (callerStateName emit04) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit04)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit04.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit04).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit04Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit04.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit04.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit04 emit04Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

theorem emit05_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit05) source)
    (sourceBundle : StateBundle source (callerStateName emit05) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit05)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit05.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit05).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit05Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit05.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit05.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit05 emit05Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

theorem emit06_equivalent
    (a : EntryInput) (source target : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col available : Nat)
    (sourceLive : LiveFrame (sourceFunction emit06) source)
    (sourceBundle : StateBundle source (callerStateName emit06) slots)
    (sourceInputs : Inputs source (s.values (callerStateName emit06)))
    (sourceReady : FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col))
    (sourcePrepared : prepareCall S4Shape.V2.shapeProgram source [] "emit" emit06.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col))
    (sourceStorage : InputContract lexerS3 a source.state.mem)
    (targetShape : target.frame.bindings.map (·.decl) = (targetFunction emit06).locals)
    (targetDistinct : CellDistinct target.frame)
    (beforeReads : Operational.Reads id source.frame source.state target.frame target.state)
    (beforePublic : Operational.PublicState source.state target.state)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)))
    (arguments : ∀ item ∈ emitSnapshotItems emit06Certificate.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value)
    (tokens : Tokens a target) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ sourceAfter targetAfter,
      Nonempty (Prefix S4Shape.V2.shapeProgram a {source with todo := .stmt emit06.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a emit06.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.frame = target.frame ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  exact emit_call_equivalent emit06 emit06Certificate a source target slots s kind begin finish col available
    sourceLive sourceBundle sourceInputs sourceReady sourcePrepared sourceStorage targetShape targetDistinct
    beforeReads beforePublic lengths arguments tokens bounds

#print axioms emit00_equivalent
#print axioms emit06_equivalent
end SInline.Sites
