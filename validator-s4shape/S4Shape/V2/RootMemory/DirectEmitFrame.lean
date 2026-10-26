import S4Shape.V2.EmitRuns
import Validator.Showcase.LexerCore.RootEof.Bundle

-- @ref LLP 0002.003#118-s4-the-route — direct twelve-cell literal emit frame; no suspended caller cell map.
namespace S4Shape.V2.RootMemory.DirectEmit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def emitBindings (base : Nat) (slots : StateSlots) : List Binding :=
  ((indexedBindings shapeEmit.locals).take 4).map (shiftBinding base) ++
    stateBindings "s@989" slots ++
    ((indexedBindings shapeEmit.locals).drop 12).map (shiftBinding base)

def emitInitialFrame (base : Nat) (buffers : List Buffer) : Frame :=
  ⟨"emit",(indexedBindings shapeEmit.locals).map (shiftBinding base),buffers,[]⟩

def emitInitialSlots (base : Nat) : StateSlots :=
  ⟨base+4,base+5,base+6,base+7,base+8,base+9,base+10,base+11,base+4⟩

 theorem emit_allocation : allocatedBindings 0 shapeEmit.locals = indexedBindings shapeEmit.locals := by decide +kernel
 theorem emit_unique : distinct (shapeEmit.locals.map (·.name)) = true := by decide +kernel
 theorem emit_locals_valid : shapeEmit.locals.all (·.ty.valid) = true := by decide +kernel
 theorem emit_results : shapeEmit.results = [] := rfl
 theorem emit_params : shapeEmit.params =
    [.buffer ⟨"toks","Token",true⟩,.value "kind@937",.value "begin@948",.value "end@961",.value "col@972",
      .inout (LexState.names "s@989")] := rfl
 theorem emit_lookup : shapeProgram.function "emit" = .ok shapeEmit := rfl

 theorem emit_initial_root (base : Nat) (buffers : List Buffer) :
    rootBindings (Frame.mk "emit" ((indexedBindings shapeEmit.locals).map (shiftBinding base)) buffers []) (LexState.names "s@989") =
      .ok (stateBindings "s@989" (emitInitialSlots base)) := by
  simp [rootBindings,emitInitialFrame,LexState.names,Frame.binding,indexedBindings,
    shapeEmit,literalEmit,List.zipIdx,List.idxOf_cons,distinct,List.eraseDups_cons,shiftBinding,emitInitialSlots,stateBindings,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem emit_borrowed_layout (base : Nat) (slots : StateSlots) :
    ((indexedBindings shapeEmit.locals).map (shiftBinding base)).map
      (fun b => match ((stateBindings "s@989" (emitInitialSlots base)).zip (stateBindings "s@5117" slots)).find?
          (fun pair => pair.1.decl.name == b.decl.name) with
        | none => b
        | some (_,src) => { b with cell := src.cell,root := src.root }) = emitBindings base slots := by
  rfl


def emitLayout (base : Nat) (slots : StateSlots) : List Binding :=
  [⟨⟨"kind@937",(.int .w32 .unsigned .machine),"kind@937"⟩,base,base⟩,
   ⟨⟨"begin@948",(.int .w64 .unsigned .size),"begin@948"⟩,base+1,base+1⟩,
   ⟨⟨"end@961",(.int .w64 .unsigned .size),"end@961"⟩,base+2,base+2⟩,
   ⟨⟨"col@972",(.int .w64 .unsigned .size),"col@972"⟩,base+3,base+3⟩,
   ⟨⟨"s@989.ntok",(.int .w64 .unsigned .size),"s@989"⟩,slots.ntok,slots.root⟩,
   ⟨⟨"s@989.nref",(.int .w64 .unsigned .size),"s@989"⟩,slots.nref,slots.root⟩,
   ⟨⟨"s@989.depth",(.int .w64 .unsigned .size),"s@989"⟩,slots.depth,slots.root⟩,
   ⟨⟨"s@989.line",(.int .w32 .unsigned .machine),"s@989"⟩,slots.line,slots.root⟩,
   ⟨⟨"s@989.base",(.int .w64 .unsigned .size),"s@989"⟩,slots.base,slots.root⟩,
   ⟨⟨"s@989.seen",(.int .w64 .unsigned .size),"s@989"⟩,slots.seen,slots.root⟩,
   ⟨⟨"s@989.first",(.int .w32 .unsigned .machine),"s@989"⟩,slots.first,slots.root⟩,
   ⟨⟨"s@989.second",(.int .w32 .unsigned .machine),"s@989"⟩,slots.second,slots.root⟩]

theorem emit_bindings_layout (base : Nat) (slots : StateSlots) :
    emitBindings base slots = emitLayout base slots := rfl

def emitFrame (a : EntryInput) (c : Config) (slots : StateSlots) : Frame :=
  ⟨"emit",emitBindings c.state.nextCell slots,
    ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩ ::
      c.frame.buffers.filter (·.role == .constant),[]⟩

def emitState (c : Config) (kind begin finish col : Nat) : State :=
  (((({ c.state with nextCell := c.state.nextCell+12 }).setCell c.state.nextCell (u32 kind)).setCell
    (c.state.nextCell+1) (u64 begin)).setCell (c.state.nextCell+2) (u64 finish)).setCell
    (c.state.nextCell+3) (u64 col)

def emitCallee (a : EntryInput) (c : Config) (slots : StateSlots) (kind begin finish col : Nat) : Config :=
  ⟨emitState c kind begin finish col,emitFrame a c slots,[.stmt shapeEmit.body],
    ⟨c.frame,c.todo,[]⟩::c.callers⟩


end S4Shape.V2.RootMemory.DirectEmit
