import Validator.Showcase.LexerCore.RootIndentScan.Relocate
import Validator.Showcase.LexerCore.RootIndentScan.ScanClosed
import Validator.Showcase.LexerCore.EmitMetadata
import Validator.Showcase.LexerCore.TemplateCall

/-!
[observed] Closed metadata of the frozen 455-local scan function; the alias
maps leave the caller's cell and root identifiers abstract.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact scan call layout.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

def scanCells (slots : StateSlots) (bad : Binding) : List Nat := slots.cells ++ [bad.cell]

def scanBinding (base : Nat) (slots : StateSlots) (bad : Binding) (b : Binding) : Binding :=
  ⟨b.decl,relocateCell base (scanCells slots bad) b.cell,
    relocateRoot base slots.root bad.root b.root⟩

def scanBindings (base : Nat) (slots : StateSlots) (bad : Binding) : List Binding :=
  (indexedBindings LaserFragment.fn_934.locals).map (scanBinding base slots bad)

def scanFrame (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) : Frame :=
  ⟨"scan_line",scanBindings c.state.nextCell slots bad,
    templateBuffers a c,LaserFragment.fn_934.results⟩

def scanState (c : Config) (start finish : Nat) : State :=
  (({c.state with nextCell := c.state.nextCell+455}).setCell c.state.nextCell (u64 finish)).setCell
    (c.state.nextCell+1) (u64 start)

def scanCallee (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding)
    (start finish : Nat) : Config :=
  ⟨scanState c start finish,scanFrame a c slots bad,[.stmt LaserFragment.fn_934.body],
    ⟨c.frame,c.todo,["$callResult267"]⟩ :: c.callers⟩

 theorem scan_cells_length (slots : StateSlots) (bad : Binding) : (scanCells slots bad).length = 9 := rfl

 theorem scan_bindings_shape (base : Nat) (slots : StateSlots) (bad : Binding) :
    (scanBindings base slots bad).map (·.decl) = LaserFragment.fn_934.locals := by
  simpa only [scanBindings,List.map_map,scanBinding,Function.comp_def]
    using indexed_declarations LaserFragment.fn_934.locals

 theorem scan_old_prefix (base : Nat) (slots : StateSlots) (bad : Binding) :
    (scanBindings base slots bad).take 11 =
      [⟨⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩,base,base⟩,
       ⟨⟨"start@1300",.int .w64 .unsigned .size,"start@1300"⟩,base+1,base+1⟩] ++
      stateBindings "s@1319" slots ++ [⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,
        bad.cell,bad.root⟩] := by rfl

#print axioms scan_bindings_shape
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
