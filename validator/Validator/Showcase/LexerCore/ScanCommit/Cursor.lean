import Validator.Showcase.LexerCore.ScanCommit.Prepare
import Validator.Showcase.LexerCore.EmitLayout

/-!
[observed] The public emit summary leaves caller temporaries unconstrained.
[inferred] Preserve the actual cursor by its cell's disjointness from the borrowed
state and the fresh emit frame, using the callee's proved complete effect.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the cursor across the inout call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem cursor_preserved (a : EntryInput) (c t stopped : Config) (slots : StateSlots)
    (kind begin finish col used count : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (bundle : StateBundle c "s@1319" slots) (frame : t.frame = c.frame)
    (state : stopped.state = t.state)
    (effect : Effect LaserFragment.fn_933 (emitEntry a c slots kind begin finish col) stopped
      (TokenRange a count used) ["s@989.ntok"]) :
    t.frame.read t.state "i@1393" = c.frame.read c.state "i@1393" := by
  obtain ⟨b,hb,decl⟩ := binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == "i@1393") =
      some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ from rfl)
  have bound := (live.bounds b (binding_member hb)).1
  have ne (d : Binding) (member : d ∈ stateBindings "s@1319" slots) : d.cell ≠ b.cell := by
    have hd := bundle.lookup d member
    apply binding_cell_ne_of_name_ne live.distinct hd hb
    simp only [stateBindings,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp
  have n0 : slots.ntok ≠ b.cell := ne ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings])
  have n1 : slots.nref ≠ b.cell := ne ⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slots.nref,slots.root⟩ (by simp [stateBindings])
  have n2 : slots.depth ≠ b.cell := ne ⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slots.depth,slots.root⟩ (by simp [stateBindings])
  have n3 : slots.line ≠ b.cell := ne ⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slots.line,slots.root⟩ (by simp [stateBindings])
  have n4 : slots.base ≠ b.cell := ne ⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slots.base,slots.root⟩ (by simp [stateBindings])
  have n5 : slots.seen ≠ b.cell := ne ⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slots.seen,slots.root⟩ (by simp [stateBindings])
  have n6 : slots.first ≠ b.cell := ne ⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slots.first,slots.root⟩ (by simp [stateBindings])
  have n7 : slots.second ≠ b.cell := ne ⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slots.second,slots.root⟩ (by simp [stateBindings])
  have outside : ∀ d ∈ (emitEntry a c slots kind begin finish col).frame.bindings, d.cell ≠ b.cell := by
    change ∀ d ∈ emitBindings c.state.nextCell slots, d.cell ≠ b.cell
    simp only [emit_bindings_layout,emitLayout,List.mem_cons,List.not_mem_nil,or_false,
      forall_eq_or_imp,forall_eq]
    repeat' apply And.intro
    all_goals omega
  have cells := effect.2.2.2.2.2.2.1 b.cell
    (by change b.cell < c.state.nextCell+40; omega) outside
  have cellEq : t.state.cells b.cell = c.state.cells b.cell := by
    rw [state] at cells
    exact cells.trans (by
      simp [emitEntry,emitCallee,emitState,State.setCell,
        show b.cell ≠ c.state.nextCell from by omega,
        show b.cell ≠ c.state.nextCell+1 from by omega,
        show b.cell ≠ c.state.nextCell+2 from by omega,
        show b.cell ≠ c.state.nextCell+3 from by omega])
  simp only [frame,Frame.read,hb,Bind.bind,Except.bind,cellEq]

#print axioms cursor_preserved
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
