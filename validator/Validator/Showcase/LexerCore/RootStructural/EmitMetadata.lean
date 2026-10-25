import Validator.Showcase.LexerCore.RootStructural.StateBundle
import Validator.Showcase.LexerCore.ScanStateBundle
import Validator.Showcase.LexerCore.EndpointMetadata

/-!
[observed] Emit's scalar copies occupy slots 0–3; slots 4–11 are one inout
root and are replaced by the caller's state cells during argument preparation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — concrete emit frame metadata.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def emitBindings (base : Nat) (slots : StateSlots) : List Binding :=
  ((indexedBindings LaserFragment.fn_933.locals).take 4).map (shiftBinding base) ++
    stateBindings "s@989" slots ++
    ((indexedBindings LaserFragment.fn_933.locals).drop 12).map (shiftBinding base)

def emitInitialFrame (base : Nat) (buffers : List Buffer) : Frame :=
  ⟨"emit",(indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base),buffers,[]⟩

def emitInitialSlots (base : Nat) : StateSlots :=
  ⟨base+4,base+5,base+6,base+7,base+8,base+9,base+10,base+11,base+4⟩

 theorem emit_allocation : allocatedBindings 0 LaserFragment.fn_933.locals = indexedBindings LaserFragment.fn_933.locals := by decide
 theorem emit_unique : distinct (LaserFragment.fn_933.locals.map (·.name)) = true := by decide
 theorem emit_locals_valid : LaserFragment.fn_933.locals.all (·.ty.valid) = true := by decide
 theorem emit_results : LaserFragment.fn_933.results = [] := rfl
 theorem emit_params : LaserFragment.fn_933.params =
    [.buffer ⟨"toks","Token",true⟩,.value "kind@937",.value "begin@948",.value "end@961",.value "col@972",
      .inout (LexState.names "s@989")] := rfl
 theorem emit_lookup : lexerS3.function "emit" = .ok LaserFragment.fn_933 := rfl

 theorem emit_initial_root (base : Nat) (buffers : List Buffer) :
    rootBindings (Frame.mk "emit" ((indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base)) buffers []) (LexState.names "s@989") =
      .ok (stateBindings "s@989" (emitInitialSlots base)) := by
  simp [rootBindings,emitInitialFrame,LexState.names,Frame.binding,indexedBindings,
    LaserFragment.fn_933,List.zipIdx,List.idxOf_cons,distinct,List.eraseDups_cons,shiftBinding,emitInitialSlots,stateBindings,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem emit_borrowed_layout (base : Nat) (slots : StateSlots) :
    ((indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base)).map
      (fun b => match ((stateBindings "s@989" (emitInitialSlots base)).zip (stateBindings "s@5117" slots)).find?
          (fun pair => pair.1.decl.name == b.decl.name) with
        | none => b
        | some (_,src) => { b with cell := src.cell,root := src.root }) = emitBindings base slots := by
  rfl

#print axioms emit_allocation
#print axioms emit_borrowed_layout
end Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
